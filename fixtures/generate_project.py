#!/usr/bin/env python3
"""Generate the compact project fixtures (ticket 0144).

The original model is the source of truth for a valid `schema_version: 1` project. This script
builds the fixture from ``app.model.new_project()``, shrinks the patterns so the file stays small,
adds unknown top-level/group/pad fields, validates with the oracle itself, and writes
``fixtures/project/{minimal,full}.json``.

Usage:

    MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_project.py
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = Path(os.environ.get("MACHINISTA_ORACLE", "/home/riban/Apps/machinista"))
sys.path.insert(0, str(ORACLE))

from app.model import new_project, validate_project  # noqa: E402


def compact(project: dict, steps: int) -> dict:
    for group in project["groups"]:
        group["patterns"] = [
            [[False] * steps for _ in range(16)] for _ in range(16)
        ]
        group["pattern_lengths"] = {}
        group["events"] = {}
        group["extra_events"] = {}
        group["automation"] = {}
    return project


def write(name: str, project: dict) -> None:
    path = HERE / "project" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(project, indent=2) + "\n"
    path.write_text(text)
    print(f"wrote {path.relative_to(HERE.parent)} ({len(text)} bytes)")


def main() -> int:
    minimal = compact(new_project(), 1)
    minimal["name"] = "UNTITLED"
    minimal["tempo"] = 120.0
    minimal["song"] = []
    validate_project(minimal)
    write("minimal.json", minimal)

    full = compact(new_project(), 4)
    full["name"] = "MVP FIXTURE"
    full["tempo"] = 122.0
    full["file_id"] = "PROJECT-0001"
    full["song"] = [0, 1, 0]
    full["unknown_top"] = {"nested": [1, 2, 3], "keep": "me"}
    for index, group in enumerate(full["groups"]):
        group["unknown_group"] = {"index": index}
        group["pads"][0]["unknown_pad"] = {"keep": True}
        group["pads"][0]["plugins"] = []
    full["groups"][0]["patterns"][0][0][2] = True
    validate_project(full)
    write("full.json", full)

    rich = compact(new_project(), 4)
    rich["name"] = "M2 RICH FIXTURE"
    rich["tempo"] = 128
    rich["file_id"] = "PROJECT-0002"
    rich["song"] = [0, 1]
    rich["timing"] = {
        "grid": "1/16",
        "grid_on": True,
        "nudge": "1/16",
        "swing": 12,
        "strength": 100,
        "target": "GROUP",
        "metro": True,
        "metro_level": 40,
        "count_bars": 1,
        "record_quantize": True,
    }
    rich["groove"] = {"amount": 25, "cycle": "1/16", "invert": False}
    rich["scenes"][1] = [0] * len(rich["groups"])
    rich["groups"][0]["pattern_lengths"] = {"0": 4}
    rich["groups"][0]["patterns"][0][0][2] = True
    rich["groups"][0]["events"] = {
        "0:0:2": {
            "velocity": 100,
            "probability": 100,
            "length": 24,
            "note": 60,
        }
    }
    rich["groups"][0]["extra_events"] = {
        "0:0:12": {
            "velocity": 80,
            "probability": 100,
            "length": 12,
        }
    }
    rich["groups"][0]["automation"] = {
        "0:0:value:-1:gain": {"base": 80, "points": {"0": 80, "48": 100}}
    }
    pad = rich["groups"][0]["pads"][0]
    pad.update(
        sample="samples/pad1-440.wav",
        start=0,
        end=48000,
        name="Sine Pad",
        zones=[
            {
                "sample": "samples/pad1-440.wav",
                "start": 0,
                "end": 48000,
                "loop": True,
                "loop_start": 0,
                "loop_end": 48000,
                "xfade": 0,
                "tune": 0,
                "gain": 100,
                "pan": 0,
                "root": 60,
                "attack": 0,
                "decay": 0,
                "key_lo": 0,
                "key_hi": 127,
                "vel_lo": 1,
                "vel_hi": 127,
            }
        ],
        sampler={"type": "ADSR", "polyphony": 8, "attack": 0, "decay": 250, "sustain": 100, "release": 100},
        routing={"midi_send": False, "midi_target": "NONE"},
    )
    rich["arrangement"] = {
        "mode": "CLIPS",
        "clips": [
            {
                "id": "0123456789abcdef0123456789abcdef",
                "group": 0,
                "pattern": 0,
                "start": 0,
                "length": 96,
                "offset": 0,
            }
        ],
    }
    rich["unknown_rich"] = {"kept": True}
    validate_project(rich)
    write("rich.json", rich)

    play = json.loads(json.dumps(rich))
    play["name"] = "PLAY FIXTURE"
    play_pad = play["groups"][0]["pads"][0]
    play_pad["sample"] = "../../assets/audio/pad1-440.wav"
    for zone in play_pad.get("zones", []):
        zone["sample"] = "../../assets/audio/pad1-440.wav"
    validate_project(play)
    play_path = HERE / "play" / "project.json"
    play_path.parent.mkdir(parents=True, exist_ok=True)
    play_path.write_text(json.dumps(play, indent=2) + "\n")
    print(f"wrote {play_path.relative_to(HERE.parent)} ({len(json.dumps(play, indent=2))} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
