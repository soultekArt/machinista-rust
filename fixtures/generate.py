#!/usr/bin/env python3
"""Regenerate the protocol golden fixtures from the original Machinista checkout.

The original checkout is the oracle (plan 0121, decision 10). This script reads it and
never writes into it: every path under ``ORACLE`` is opened read-only, the temporary
capture files live in a ``tempfile`` directory, and the only files written are the JSON
fixtures beside this script.

Usage:

    MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate.py

Environment:
    MACHINISTA_ORACLE      oracle checkout (default: /home/riban/Apps/machinista)
    MACHINISTA_MK2_MONITOR oracle replay binary (default: $ORACLE/build/mk2_monitor)
    MACHINISTA_MK3_ENCODER oracle frame encoder (default: $ORACLE/build/mk3_frame_encoder)

The MK2 input and pad expectations are produced by the oracle's own ``mk2_monitor
--replay`` decoder, not re-derived here. The MK3 expectations come from the oracle's
Python protocol modules. See fixtures/README.md for the citation of every constant.
"""

from __future__ import annotations

import hashlib
import json
import os
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = Path(os.environ.get("MACHINISTA_ORACLE", "/home/riban/Apps/machinista"))
MK2_MONITOR = Path(os.environ.get("MACHINISTA_MK2_MONITOR", ORACLE / "build" / "mk2_monitor"))
MK3_ENCODER = Path(os.environ.get("MACHINISTA_MK3_ENCODER", ORACLE / "build" / "mk3_frame_encoder"))

sys.path.insert(0, str(ORACLE))

from app import mk2_protocol, mk3_graphics, mk3_protocol  # noqa: E402


def oracle_identity() -> dict[str, str]:
    def git(*arguments: str) -> str:
        try:
            return subprocess.run(
                ["git", "-C", str(ORACLE), *arguments],
                capture_output=True,
                text=True,
                check=True,
            ).stdout.strip()
        except (OSError, subprocess.CalledProcessError):
            return ""

    return {
        "checkout": str(ORACLE),
        "branch": git("rev-parse", "--abbrev-ref", "HEAD") or "unknown",
        "commit": git("rev-parse", "--short", "HEAD") or "unknown",
        "captured": "2026-12-07",
    }


def write(name: str, payload: dict) -> None:
    path = HERE / name
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(payload, indent=2, sort_keys=True) + "\n"
    path.write_text(text)
    print(f"wrote {path.relative_to(HERE.parent)} ({len(text)} bytes)")


def run_mk2_replay(steps: list[tuple[int, bytes]]) -> list[list[dict]]:
    """Feed (elapsed_ms, report) pairs to the oracle decoder; return events per step.

    ``mk2_monitor --replay`` reads ``{"elapsed_ns": N, "hex": "..."}`` lines and prints one
    JSON event per line (tools/mk2_monitor.cpp:56-90). Event timestamps are the report's
    own ``elapsed_ns``, so they group back onto the step that produced them.
    """
    with tempfile.TemporaryDirectory() as directory:
        capture = Path(directory) / "capture.jsonl"
        capture.write_text(
            "".join(
                json.dumps({"elapsed_ns": ms * 1_000_000, "hex": report.hex()}) + "\n"
                for ms, report in steps
            )
        )
        result = subprocess.run(
            [str(MK2_MONITOR), "--replay", str(capture)],
            capture_output=True,
            text=True,
            check=True,
        )
    if result.stderr.strip():
        print(f"  mk2_monitor: {result.stderr.strip()}")
    grouped: dict[int, list[dict]] = {ms: [] for ms, _ in steps}
    for line in result.stdout.splitlines():
        if not line.strip():
            continue
        event = json.loads(line)
        elapsed_ms = event["elapsed_ns"] // 1_000_000
        event.pop("monotonic_ns", None)
        grouped.setdefault(elapsed_ms, []).append(event)
    return [grouped[ms] for ms, _ in steps]


# ---------------------------------------------------------------- MK2 input (0x01)

def mk2_input_report(buttons: int, master: int, knobs: list[int]) -> bytes:
    """25-byte 0x01 report: id, 7 button bytes, master nibble, 8 little-endian knobs.

    Layout from app/mk2_protocol.py:66-84 (ButtonsDecoder) and
    src/controller/maschine_mk2.cpp:17-33.
    """
    report = bytearray(25)
    report[0] = 0x01
    report[1:8] = buttons.to_bytes(7, "little")
    report[8] = master & 0x0F
    for index, value in enumerate(knobs):
        struct.pack_into("<H", report, 9 + index * 2, value)
    return bytes(report)


def mk2_input_fixture() -> None:
    steps = [
        (0, mk2_input_report(0, 0, [0, 100, 0, 0, 0, 0, 0, 999])),
        (10, mk2_input_report(0, 0, [0, 100, 0, 0, 0, 0, 0, 999])),
        # CONTROL (bit 8), STEP (9) and PLAY (36) go down; master +1, knob 1 +5,
        # knob 2 -10, knob 8 wraps 999 -> 0 (+1 on the 1000-count dial).
        (20, mk2_input_report((1 << 8) | (1 << 9) | (1 << 36), 1, [5, 90, 0, 0, 0, 0, 0, 0])),
        # STEP comes up, GROUP A (bit 24) goes down, master +2, knob 1 -3.
        (30, mk2_input_report((1 << 8) | (1 << 24) | (1 << 36), 3, [2, 90, 0, 0, 0, 0, 0, 0])),
        (40, mk2_input_report(0, 3, [2, 90, 0, 0, 0, 0, 0, 0])),
    ]
    events = run_mk2_replay(steps)
    write(
        "mk2/input-0x01.json",
        {
            "source": "app/mk2_protocol.py:66 (ButtonsDecoder); src/controller/maschine_mk2.cpp:17 (MaschineMk2Decoder)",
            "oracle": oracle_identity(),
            "report": "0x01, 25 bytes: id, 7 button bytes LE, master counter nibble, 8x u16 LE knobs",
            "steps": [
                {"elapsed_ms": ms, "report": report.hex(), "events": step_events}
                for (ms, report), step_events in zip(steps, events)
            ],
        },
    )


# ------------------------------------------------------------------ MK2 pads (0x20)

def mk2_pad_report(pressures: dict[int, int]) -> bytes:
    """65-byte 0x20 report: id, two identical 16-entry scans of (low, channel|high).

    Layout from src/controller/mikro_mk1.cpp:57-82 and the sequence in
    tests/maschine_mk2_test.cpp:32-40.
    """
    report = bytearray(65)
    report[0] = 0x20
    for scan in range(2):
        for channel in range(16):
            value = pressures.get(channel, 0) & 0xFFF
            offset = 1 + scan * 32 + channel * 2
            report[offset] = value & 0xFF
            report[offset + 1] = (channel << 4) | ((value >> 8) & 0x0F)
    return bytes(report)


def mk2_pad_fixture() -> None:
    # Channel 12 is slot 0 (PAD_1) and channel 15 is slot 3 (PAD_4) per
    # app/mk2_protocol.py:22 PAD_SLOTS and src/controller/mikro_mk1.cpp:44.
    steps = [
        (0, mk2_pad_report({})),
        (10, mk2_pad_report({12: 120})),   # light hit
        (20, mk2_pad_report({12: 400})),   # held, pressure changes
        (40, mk2_pad_report({})),          # lift
        (50, mk2_pad_report({})),          # 10 ms after the lift: PadOff
        (60, mk2_pad_report({12: 114})),   # graze inside the rebound guard: ignored
        (70, mk2_pad_report({})),
        (100, mk2_pad_report({12: 900})),  # honest re-strike
        (110, mk2_pad_report({12: 0})),
        (120, mk2_pad_report({12: 0})),
        (130, mk2_pad_report({15: 120})),  # independent pad still plays
    ]
    events = run_mk2_replay(steps)
    write(
        "mk2/pads-0x20.json",
        {
            "source": "src/controller/mikro_mk1.cpp:57 (MikroMk1Decoder::decode pads); app/mk2_protocol.py:22 (PAD_SLOTS)",
            "oracle": oracle_identity(),
            "report": "0x20, 65 bytes: id, two 16-entry scans of (pressure low byte, channel nibble | pressure high nibble)",
            "steps": [
                {"elapsed_ms": ms, "report": report.hex(), "events": step_events}
                for (ms, report), step_events in zip(steps, events)
            ],
        },
    )


def mk2_session_fixture() -> None:
    """The simulator's event shape over a short decoded session.

    tools/mk2_sim.py:34 emits one JSON line per event with
    {elapsed_ns, kind, raw_control, name, value, monotonic_ns}. The monitor's replay
    output is the same shape (tools/mk2_monitor.cpp:21-29).
    """
    steps = [
        (0, mk2_input_report(0, 0, [0] * 8)),
        (10, mk2_input_report(1 << 8, 0, [0] * 8)),
        (20, mk2_pad_report({})),
        (30, mk2_pad_report({12: 900})),
        (40, mk2_input_report(0, 1, [0] * 8)),
        (50, mk2_pad_report({12: 0})),
        (60, mk2_pad_report({12: 0})),
    ]
    events = run_mk2_replay(steps)
    session = [event for step_events in events for event in step_events]
    write(
        "mk2/replay-session.json",
        {
            "source": "tools/mk2_monitor.cpp:21 (print_events); tools/mk2_sim.py:34 (event shape)",
            "oracle": oracle_identity(),
            "note": "Synthetic session, no personal data; replay transport input for ticket 0133.",
            "events": session,
        },
    )


# ------------------------------------------------------------------ MK2 LEDs (0x80/81/82)

def mk2_led_fixture() -> None:
    buttons = {
        "CONTROL": 127,
        "PLAY": 100,
        "REC": 20,
        "SHIFT": 127,
        "SCENE": 64,
        "MUTE": 1,
    }
    pads = {0: (127, 0, 0), 3: (0, 127, 0), 12: (0, 0, 127), 15: (127, 127, 0)}
    groups = {"A": (127, 0, 0), "H": (0, 0, 127)}
    mono, group, pad = mk2_protocol.led_reports(buttons, pads, groups)
    write(
        "mk2/leds.json",
        {
            "source": "app/mk2_protocol.py:28 (led_reports); captures/maschine-mk2-hardware-map.json (button_leds, group_leds, pads)",
            "oracle": oracle_identity(),
            "note": "Brightness is 0-127. Pads are keyed by logical slot 0-15, groups by letter A-H.",
            "state": {"buttons": buttons, "pads": {str(k): list(v) for k, v in pads.items()}, "groups": groups},
            "reports": [mono.hex(), group.hex(), pad.hex()],
        },
    )


# ------------------------------------------------------------- MK2 displays (0xe0/0xe1)

def mk2_draw_text(pixels: bytearray, x: int, y: int, text: str) -> None:
    """Draw with the oracle's `bold7` face, one pixel between glyphs.

    Glyph bitmaps come from `app/mk2_font.py` (the seven-row MK2 face); the Rust test card
    embeds the same glyphs, and the fixture pins the result.
    """
    from app.mk2_font import FONTS

    glyphs = FONTS["bold7"]
    for character in text:
        rows = glyphs.get(character, glyphs[" "])
        for dy, row in enumerate(rows):
            for dx, bit in enumerate(row):
                if bit == "1":
                    px, py = x + dx, y + dy
                    if 0 <= px < 256 and 0 <= py < 64:
                        pixels[py * 256 + px] = 1
        x += len(rows[0]) + 1


def mk2_text_width(text: str) -> int:
    from app.mk2_font import FONTS

    glyphs = FONTS["bold7"]
    return sum(len(glyphs.get(character, glyphs[" "])[0]) + 1 for character in text) - 1


def mk2_test_card() -> bytes:
    """256x64 1-bit test card, row-major, one byte per pixel (0 or 1).

    Layout, fixed here so the fixture is reproducible and ticket 0129 can draw the same
    card: a one-pixel frame, `MACHINISTA RUST` at the top, `MK2 OK` under it, a 16-pixel
    checkerboard band split at the centre, and `LEFT`/`RIGHT` captions at the bottom.
    """
    width, height = 256, 64
    pixels = bytearray(width * height)
    for x in range(width):
        pixels[x] = 1
        pixels[(height - 1) * width + x] = 1
    for y in range(height):
        pixels[y * width] = 1
        pixels[y * width + width - 1] = 1

    def centered(text: str, y: int) -> None:
        mk2_draw_text(pixels, (width - mk2_text_width(text)) // 2, y, text)

    centered("MACHINISTA RUST", 4)
    centered("MK2 OK", 16)
    for y in range(28, 43):
        for x in range(2, width - 2):
            if (x // 8 + y // 8) % 2 == 0:
                pixels[y * width + x] = 1
    for y in range(28, 43):
        pixels[y * width + width // 2] = 1
    mk2_draw_text(pixels, 8, 50, "LEFT")
    mk2_draw_text(pixels, width - 8 - mk2_text_width("RIGHT"), 50, "RIGHT")
    return bytes(pixels)


def mk2_display_fixture() -> None:
    pixels = mk2_test_card()
    reports = []
    expected = []
    for display in (0, 1):
        chunks = mk2_protocol.display_reports(pixels, display)
        packed = b"".join(chunk[9:265] for chunk in chunks)
        reports.extend(chunk.hex() for chunk in chunks)
        expected.append(packed.hex())
    write(
        "mk2/display-testcard.json",
        {
            "source": "app/mk2_protocol.py:38 (display_reports); captures/maschine-mk2-hardware-map.json displays",
            "oracle": oracle_identity(),
            "note": "Two displays, eight 265-byte chunks each (0xe0 left, 0xe1 right). Payload is 256x64 1-bit, row-major, MSB first.",
            "chunks": 8,
            "report_length": 265,
            "pixels": {"width": 256, "height": 64, "packing": "row-major MSB first"},
            "reports": reports,
            "packed": expected,
        },
    )


# ---------------------------------------------------------------- MK3 input (0x01)

def mk3_input_report(buttons: int, counters: list[int], strip: int, pedals: tuple[int, int, int]) -> bytes:
    """42-byte 0x01 report per app/mk3_protocol.py:47 (Decoder.decode).

    Layout: id, 10 button bytes LE, master counter, 8x u16 LE knobs, 2 unused bytes,
    u16 strip, 4 unused bytes, 3x u16 pedal.
    """
    report = bytearray(42)
    report[0] = 0x01
    report[1:11] = buttons.to_bytes(10, "little")
    report[11] = counters[0] & 0x0F
    for index, value in enumerate(counters[1:]):
        struct.pack_into("<H", report, 12 + index * 2, value)
    struct.pack_into("<H", report, 30, strip)
    for index, value in enumerate(pedals):
        struct.pack_into("<H", report, 36 + index * 2, value)
    return bytes(report)


def mk3_decode(reports: list[bytes]) -> list[list[dict]]:
    decoder = mk3_protocol.Decoder()
    return [decoder.decode(report) for report in reports]


def mk3_input_fixture() -> None:
    reports = [
        mk3_input_report(0, [0] * 9, 0, (0, 0, 0)),
        # GROUP A (bit 8), PLAY (bit 45), MASTER TOUCH (71); master +1, knob 1 +5.
        mk3_input_report((1 << 8) | (1 << 45) | (1 << 71), [1, 5, 0, 0, 0, 0, 0, 0, 0], 512, (0, 0, 0)),
        # Release PLAY, strip moves, pedal 1 crosses the 16-count threshold.
        mk3_input_report((1 << 8) | (1 << 71), [3, 4, 0, 0, 0, 0, 0, 0, 0], 1024, (300, 0, 0)),
        mk3_input_report(0, [3, 4, 0, 0, 0, 0, 0, 0, 0], 1024, (10, 0, 0)),
    ]
    write(
        "mk3/input-0x01.json",
        {
            "source": "app/mk3_protocol.py:47 (Decoder.decode, 42-byte report); docs/MK3_SUPPORT.md",
            "oracle": oracle_identity(),
            "report": "0x01, 42 bytes: id, 10 button bytes LE, master nibble, 8x u16 knobs, u16 strip at 30, 3x u16 pedal at 36",
            "reports": [
                {"report": report.hex(), "events": events}
                for report, events in zip(reports, mk3_decode(reports))
            ],
        },
    )


# ----------------------------------------------------------------- MK3 pads (0x02)

def mk3_pad_report(entries: list[tuple[int, int, int]]) -> bytes:
    """64-byte 0x02 report: id, packed triples (raw, kind nibble | value high, value low).

    The decoder stops at the first all-zero triple after the first entry
    (app/mk3_protocol.py:58), so callers send only the pads that changed plus the
    implicit terminator.
    """
    report = bytearray(64)
    report[0] = 0x02
    for index, (raw, kind, value) in enumerate(entries):
        offset = 1 + index * 3
        report[offset] = raw
        report[offset + 1] = (kind << 4) | ((value >> 8) & 0x0F)
        report[offset + 2] = value & 0xFF
    return bytes(report)


def mk3_pad_fixture() -> None:
    # raw 12 is slot 0 (PAD_1) and raw 15 is slot 3 (PAD_4), app/mk3_protocol.py:22.
    # Kind nibbles: 0 contact, 1 attack, 2 release, 4 pressure.
    reports = [
        mk3_pad_report([]),
        mk3_pad_report([(12, 0, 800)]),
        mk3_pad_report([(12, 1, 900)]),
        mk3_pad_report([(12, 4, 1200)]),
        mk3_pad_report([(12, 2, 0)]),
        mk3_pad_report([(15, 1, 2000)]),
    ]
    write(
        "mk3/pads-0x02.json",
        {
            "source": "app/mk3_protocol.py:52 (Decoder.decode, 64-byte report); app/mk3_pads.py",
            "oracle": oracle_identity(),
            "report": "0x02, 64 bytes: id, 21 triples (raw pad, kind nibble | value high nibble, value low byte)",
            "kinds": {"0x0": "contact", "0x1": "attack", "0x2": "release", "0x3": "release", "0x4": "pressure"},
            "reports": [
                {"report": report.hex(), "events": events}
                for report, events in zip(reports, mk3_decode(reports))
            ],
        },
    )


# ---------------------------------------------------------------- MK3 LEDs (0x80/0x81)

def mk3_led_fixture() -> None:
    # LED_NAMES covers the 62 lights of the 0x80 report; the 0x81 report's 41
    # entries are unnamed in the oracle. Four named lights are lit.
    values = [0] * 103
    by_name = {"CHANNEL": 127, "GROUP A": 100, "PLAY": 64, "MASTER DOWN": 1}
    for name, value in by_name.items():
        values[mk3_protocol.LED_NAMES.index(name)] = value
    first, second = mk3_protocol.led_reports(values)
    write(
        "mk3/leds.json",
        {
            "source": "app/mk3_protocol.py:76 (led_reports, LED_NAMES at :24)",
            "oracle": oracle_identity(),
            "note": "103 brightness values 0-127; the first 62 are LED_NAMES, split 62/41 across 0x80 and 0x81.",
            "values": values,
            "names": list(mk3_protocol.LED_NAMES),
            "reports": [first.hex(), second.hex()],
        },
    )


# ------------------------------------------------------------- MK3 display (0x84)

def mk3_test_image() -> bytes:
    """480x272 RGB test image: eight vertical colour bars and a one-pixel frame."""
    width, height = mk3_protocol.WIDTH, mk3_protocol.HEIGHT
    bars = [
        (255, 128, 0), (17, 22, 30), (255, 48, 79), (60, 200, 120),
        (80, 120, 255), (250, 220, 60), (240, 240, 240), (0, 0, 0),
    ]
    image = bytearray(width * height * 3)
    for y in range(height):
        for x in range(width):
            colour = bars[(x * len(bars)) // width]
            if x == 0 or y == 0 or x == width - 1 or y == height - 1:
                colour = (255, 255, 255)
            offset = (y * width + x) * 3
            image[offset:offset + 3] = bytes(colour)
    return bytes(image)


def mk3_frame_fixture() -> None:
    from PIL import Image

    from app.mk3_frame_encoder import FrameEncoder

    rgb = mk3_test_image()
    image = Image.frombytes("RGB", (mk3_protocol.WIDTH, mk3_protocol.HEIGHT), rgb)
    pixels = mk3_graphics.rgb565(image)
    encoder = FrameEncoder(path=MK3_ENCODER)
    try:
        frame = encoder.encode(rgb, 0)
    finally:
        encoder.close()
    write(
        "mk3/frame-0x84.json",
        {
            "source": "app/mk3_protocol.py:64 (display_packet); app/mk3_frame_encoder.py:14 (FrameEncoder); tools/mk3_frame_encoder.cpp",
            "oracle": oracle_identity(),
            "note": "Full 480x272 frame, display 0, run-length stream. Trailer 03 00 00 00 40 00 00 00.",
            "display": 0,
            "width": mk3_protocol.WIDTH,
            "height": mk3_protocol.HEIGHT,
            "packet": frame.packet.hex(),
            "pixels_sha256": hashlib.sha256(pixels).hexdigest(),
            "pixels_bytes": len(pixels),
        },
    )


# ------------------------------------------------------------------ hardware map check

def cross_check() -> None:
    """Compare the protocol modules with captures/maschine-mk2-hardware-map.json.

    Disagreements are printed and recorded in the README, never "fixed" in the fixture.
    """
    hardware = json.loads((ORACLE / "captures" / "maschine-mk2-hardware-map.json").read_text())
    problems = []
    displays = hardware["displays"]
    if displays["count"] != 2 or displays["width"] != 256 or displays["height"] != 64:
        problems.append(f"display geometry {displays['count']}x{displays['width']}x{displays['height']}")
    if displays["report_ids"] != [0xE0, 0xE1] or displays["report_length"] != 265:
        problems.append(f"display report ids/length {displays['report_ids']} {displays['report_length']}")
    if tuple(hardware["buttons"]) != mk2_protocol.BUTTONS:
        problems.append("button order differs from mk2_protocol.BUTTONS")
    # The map lists every button light with its report id: 0x82 (130) is the mono
    # button report, 0x81 (129) the group/transport report. Compare each slice.
    mono_leds = [name for name, entry in hardware["button_leds"].items() if entry["report_id"] == 0x82]
    transport_leds = [name for name, entry in hardware["button_leds"].items() if entry["report_id"] == 0x81]
    if tuple(mono_leds) != mk2_protocol.LED_BUTTONS:
        problems.append("0x82 button LED order differs from mk2_protocol.LED_BUTTONS")
    if tuple(transport_leds) != mk2_protocol.TRANSPORT:
        problems.append("0x81 transport LED order differs from mk2_protocol.TRANSPORT")
    pads = hardware["pads"]
    if len(pads) != 16:
        problems.append(f"pad count {len(pads)}")
    write(
        "mk2/hardware-map-check.json",
        {
            "source": "captures/maschine-mk2-hardware-map.json vs app/mk2_protocol.py",
            "oracle": oracle_identity(),
            "checked": [
                "display count, geometry, report ids and length",
                "48-button order",
                "39-button LED order",
                "16 pad entries",
            ],
            "disagreements": problems,
        },
    )
    if problems:
        print("hardware map disagreements:")
        for problem in problems:
            print(f"  - {problem}")
    else:
        print("hardware map agrees with the protocol modules")


def main() -> int:
    for tool in (MK2_MONITOR, MK3_ENCODER):
        if not tool.exists():
            print(f"missing oracle tool: {tool}", file=sys.stderr)
            return 1
    mk2_input_fixture()
    mk2_pad_fixture()
    mk2_session_fixture()
    mk2_led_fixture()
    mk2_display_fixture()
    mk3_input_fixture()
    mk3_pad_fixture()
    mk3_led_fixture()
    mk3_frame_fixture()
    cross_check()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
