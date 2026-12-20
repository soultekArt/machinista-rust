#!/usr/bin/env python3
"""Generate the MK2 controller-core golden screen fixtures (ticket 0171+).

Reads the original read-only Machinista checkout, creates deterministic controller states,
renders both 256x64 screens with the original Fokus V2 MK2 renderer, and writes:

  fixtures/controller/<state>.json        the ScreenState snapshot
  fixtures/controller/<state>-left.bin    16384 bytes (0/1), row-major
  fixtures/controller/<state>-right.bin

Usage:
    MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_controller.py
"""
from __future__ import annotations

import json
import os
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = Path(os.environ.get("MACHINISTA_ORACLE", "/home/riban/Apps/machinista"))
sys.path.insert(0, str(ORACLE))
sys.path.insert(0, str(ORACLE / "tools"))

from app.model import Application  # noqa: E402
from app.controller_inputs import ControllerInputs  # noqa: E402
from app.mk2_surface import Mk2Surface  # noqa: E402
from app.mk2_display import Mk2Renderer, snapshot  # noqa: E402
from app.clip_arranger import new_clip  # noqa: E402
from app.browser import browser_from_snapshot  # noqa: E402


PAGE_NAMES = {
    "PAD": "pad",
    "GROUP": "group",
    "MUTE": "mute",
    "SOLO": "solo",
    "SCENE": "scene",
    "PATTERN": "pattern",
    "SONG": "song",
    "CLIP ARRANGER": "clip_arranger",
    "BROWSE": "browse",
    "PRESET LOAD": "preset_load",
    "STEP": "step",
    "EVENT": "event",
    "PATTERN GRID": "pattern_grid",
    "GRID EDIT": "grid_edit",
    "PROJECT": "project",
    "CONFIRM": "confirm",
    "TEMPO": "tempo",
    "OPTIONS": "options",
    "RECORD SETTINGS": "record_settings",
}


def field_json(field):
    if field is None:
        return None
    return {"label": str(field[0]), "value": str(field[1])}


def grid_json(grid):
    rows = []
    for caption, focused, cells in grid["rows"]:
        rows.append(
            {
                "caption": str(caption),
                "focused": bool(focused),
                "cells": [
                    {
                        "valid": bool(valid),
                        "present": bool(present),
                        "selected": bool(selected),
                        "cursor": bool(cursor),
                    }
                    for valid, present, selected, cursor in cells
                ],
            }
        )
    return {
        "footer": str(grid["footer"]),
        "rows": rows,
        "first": int(grid["first"]),
        "last": int(grid["last"]),
        "follow": bool(grid["follow"]),
        "columns": int(grid["columns"]),
        "playhead": grid["playhead"],
    }


def browser_json(app, state):
    directory, sources, index, prehear, _kits, _expansion = state["browser"]
    browser, index, prehear = browser_from_snapshot(state["browser"])
    entries = browser.entries()
    rows = []
    for path in entries:
        rows.append({"label": browser.label(path), "folder": bool(browser.is_folder(path))})
    return {
        "title": browser.title(),
        "entries": rows,
        "index": int(index),
        "prehear": bool(prehear),
        "sample_target": state.get("sample_target", ""),
        "error": "",
    }


def utility_json(state):
    if "utility" not in state:
        return None
    header, body, footer = state["utility"]
    return {"header": str(header), "body": [str(row) for row in body], "footer": str(footer)}


def screen_state_json(app, surface, state, page):
    keys = list(state["keys"])
    active_left = list(state.get("active_left", ()))
    active_right = list(state.get("active_right", ()))
    detail = state.get("focus_detail", state.get("position", ""))
    fields = [field_json(field) for field in state["fields"]]
    group = int(state.get("group", 0))
    timing = app.project.get("timing", {})
    out = {
        "page": PAGE_NAMES.get(state["page"], "unknown"),
        "group": group,
        "project": str(state.get("project", "")),
        "tempo": float(state.get("tempo", 0.0)),
        "position": str(state.get("position", "")),
        "transport": str(state.get("transport", "")),
        "playing": bool(state.get("playing", False)),
        "recording": bool(state.get("recording", False)),
        "count_in": bool(getattr(app, "count_remaining", 0)),
        "metronome": bool(timing.get("metro", False)),
        "settings_page": bool(state.get("settings_page", False)),
        "pad": int(getattr(app, "pad", 0)),
        "pattern": int(getattr(app, "pattern", 0)),
        "scene": int(getattr(app, "scene", 0)),
        "keys": keys,
        "active_left": active_left,
        "active_right": active_right,
        "title": str(state["title"]),
        "detail": str(detail),
        "choice": state.get("choice") or None,
        "headings": [str(state["headings"][0]), str(state["headings"][1])],
        "page_index": int(state.get("page_index", 0)),
        "page_total": int(state.get("page_total", 1)),
        "fields": fields,
        "message": str(state.get("message", "")),
        "has_channel_art": "mono_channel_art" in state,
        "channel_modules": list(state["channel_modules"]) if "channel_modules" in state else None,
        "channel_module": state.get("channel_module"),
        "signal_route": list(state["signal_route"]) if "signal_route" in state else None,
        "group_cards": [
            {"label": str(label), "present": bool(present), "selected": bool(selected)}
            for label, present, selected in state.get("group_cards", ())
        ] or None,
        "group_status": [
            {
                "label": str(label),
                "muted": bool(muted),
                "solo": bool(solo),
                "focused": bool(focused),
                "audible": bool(audible),
            }
            for label, muted, solo, focused, audible in state.get("group_status", ())
        ],
        "tiles": [
            {"label": str(label), "present": bool(present), "selected": bool(selected)}
            for label, present, selected in state.get("tiles", ())
        ] or None,
        "pad_status": [
            {
                "selected": bool(selected),
                "focused": bool(focused),
                "audible": bool(audible),
                "held": bool(held),
            }
            for selected, focused, audible, held in state.get("pad_status", ())
        ] or None,
        "arrangement": None,
        "steps": [bool(step) for step in state.get("steps", ())] if "steps" in state else None,
        "step_bank": int(state.get("bank", 0)),
        "step_cell_count": int(state.get("cell_count", 0)),
        "step_play_cell": None
        if int(state.get("play_cell", -1)) < 0
        else int(state.get("play_cell", -1)),
        "fixed_velocity": bool(getattr(app, "fixed_velocity", False)),
        "follow": bool(getattr(app, "follow", False)),
        "grid": grid_json(state["grid"]) if "grid" in state else None,
        "browser": browser_json(app, state) if "browser" in state else None,
        "utility": utility_json(state),
        "clip_arranger": None,
        "extra_mode": None,
    }
    if "arrangement" in state:
        song, index, play = state["arrangement"]
        out["arrangement"] = {
            "song": [int(scene) for scene in song],
            "index": int(index),
            "play": None if int(play) < 0 else int(play),
        }
    if "clip_arranger" in state:
        clip = state["clip_arranger"]
        selected = clip.get("selected")
        out["clip_arranger"] = {
            "first": float(clip["first"]),
            "last": float(clip["last"]),
            "groups": [[int(g), str(label)] for g, label in clip["groups"]],
            "clips": [
                [
                    int(c["group"]),
                    float(c["start"]),
                    float(c["length"]),
                    str(c["id"]),
                    bool(selected and c["id"] == selected["id"]),
                ]
                for c in clip["clips"]
            ],
            "selected": None
            if not selected
            else {
                "group": int(selected["group"]),
                "pattern": int(selected["pattern"]),
                "start": float(selected["start"]),
                "length": float(selected["length"]),
                "offset": float(selected["offset"]),
                "links": int(clip["links"]),
            },
            "group": int(clip["group"]),
            "cursor": float(clip["cursor"]),
            "phase": None if clip.get("phase") is None else float(clip["phase"]),
            "follow": bool(clip["follow"]),
            "rows": [{"label": str(label), "value": str(value)} for label, value in clip["rows"]],
            "field": int(clip["field"]),
        }
    return out


def frame_bytes(frame):
    out = bytearray(len(frame))
    for i, value in enumerate(frame):
        out[i] = 1 if value else 0
    return bytes(out)


def save_state(out: Path, name: str, app, surface, renderer):
    state = snapshot(surface)
    left, right = renderer(state)
    data = screen_state_json(app, surface, state, app.page)
    (out / f"{name}.json").write_text(json.dumps(data, indent=2) + "\n")
    (out / f"{name}-left.bin").write_bytes(frame_bytes(left))
    (out / f"{name}-right.bin").write_bytes(frame_bytes(right))
    print(f"wrote fixtures/controller/{name}")


def main() -> int:
    out = HERE / "controller"
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="machinista-controller-") as tmp:
        root = Path(tmp)
        samples = root / "samples"
        (samples / "Drums" / "Kicks").mkdir(parents=True)
        (samples / "Drums" / "Kicks" / "Kick.wav").write_bytes(b"placeholder")
        (samples / "Drums" / "Snare.wav").write_bytes(b"placeholder")
        for name in ("Warm Pad", "Deep Bass"):
            p = root / "presets" / "Sounds" / name / "Preset.json"
            p.parent.mkdir(parents=True)
            p.write_text("{}")
        for name in ("808 Kit",):
            p = root / "presets" / "Groups" / name / "Preset.json"
            p.parent.mkdir(parents=True)
            p.write_text("{}")

        a = Application(root)
        a.project["name"] = "CORE FIXTURE"
        a.project["tempo"] = 120
        a.project["groups"][0]["pads"][0].update(name="KICK 808", sample="Kick.wav")
        a.project["groups"][0]["pads"][1].update(name="SNARE RIM", sample="Snare.wav")
        a.double_pattern()
        a.put_note(0, 0, {"velocity": 100, "probability": 100, "length": 24, "note": 36})
        a.put_note(0, 192, {"velocity": 90, "probability": 100, "length": 24, "note": 36})
        a.put_note(1, 96, {"velocity": 80, "probability": 100, "length": 24, "note": 37})
        a.project["scene_created"] = [0, 1]
        a.project["pattern_created"] = [0, 1]
        a.project["scenes"][1][0] = 0
        a.project["song"] = [0, 1, 0]
        a.project["arrangement"] = {
            "mode": "CLIPS",
            "clips": [new_clip(0, 0, 0, 384), new_clip(1, 0, 384, 384)],
        }
        a.project["arrangement"]["clips"][0]["id"] = "0c477fc4f8af47b7bc4661a7703de29f"
        a.project["arrangement"]["clips"][1]["id"] = "dfdb9b0e0bbe4a40bd6984089934d131"
        a.playing = False
        a.recording = False
        a.clock_phase = -1
        a.confirmation = ("DELETE FIRST BEAT?", lambda: None, "PROJECT")

        surface = Mk2Surface(a, ControllerInputs(a))
        renderer = Mk2Renderer()
        try:
            # 0171 / 0173: live status states
            a.page = "PAD"
            a.control_level = 0
            a.channel_page = 0
            a.channel_field = 0
            a.playing = False
            a.recording = False
            save_state(out, "status-stopped", a, surface, renderer)
            a.playing = True
            a.clock_phase = 120
            save_state(out, "status-playing", a, surface, renderer)
            a.playing = True
            a.clock_phase = 0
            a.recording = False
            a.count_remaining = a.timing()["count_bars"] * 384
            save_state(out, "status-count-in", a, surface, renderer)
            a.count_remaining = 0
            a.playing = False
            a.clock_phase = -1

            # 0171/0173: tempo and record-settings status indicators.
            a.page = "TEMPO"
            save_state(out, "tempo", a, surface, renderer)
            a.project["timing"].update(count_bars=2, metro=True, metro_level=45)
            a.page = "RECORD SETTINGS"
            save_state(out, "record-settings", a, surface, renderer)
            a.project["timing"].update(count_bars=1, metro=False, metro_level=35)

            # 0172: group/pad/scene selection
            a.page = "GROUP"
            a.group = 0
            a.group_bank = 0
            save_state(out, "group", a, surface, renderer)
            a.page = "MUTE"
            a.project["groups"][0]["pads"][2]["mute"] = True
            save_state(out, "mute", a, surface, renderer)
            a.project["groups"][0]["pads"][2]["mute"] = False
            a.page = "SOLO"
            a.project["groups"][0]["pads"][1]["solo"] = True
            save_state(out, "solo", a, surface, renderer)
            a.project["groups"][0]["pads"][1]["solo"] = False
            a.page = "SCENE"
            a.scene = 1
            save_state(out, "scene", a, surface, renderer)
            a.scene = 0
            a.pattern = 1
            a.page = "PATTERN"
            save_state(out, "pattern", a, surface, renderer)
            a.pattern = 0
            a.page = "SONG"
            a.song_index = 1
            save_state(out, "song", a, surface, renderer)
            a.arranger_open()
            a.arranger_group = 0
            a.arranger_id = a.project["arrangement"]["clips"][0]["id"]
            a.arranger_cursor = 96
            a.arranger_field = 2
            save_state(out, "clip-arranger", a, surface, renderer)

            # 0174: BROWSE folder list; 0175: preset list
            a.page = "BROWSE"
            a.browser_dir = samples / "Drums"
            a.browser_index = 0
            save_state(out, "browse", a, surface, renderer)
            empty_dir = samples / "Empty"
            empty_dir.mkdir(parents=True, exist_ok=True)
            a.browser_dir = empty_dir
            a.browser_index = 0
            save_state(out, "browse-empty", a, surface, renderer)
            a.browser_dir = samples / "Drums"
            a.browser_index = 0
            a.message = "FOLDER UNAVAILABLE"
            save_state(out, "browse-error", a, surface, renderer)
            a.message = ""
            a.open_preset_load("SOUND")
            save_state(out, "preset-load", a, surface, renderer)
            saved_root = a.root
            empty_root = root / "empty-root"
            (empty_root / "presets" / "Sounds").mkdir(parents=True, exist_ok=True)
            (empty_root / "presets" / "Groups").mkdir(parents=True, exist_ok=True)
            a.root = empty_root
            a.preset_kind = "SOUND"
            a.preset_index = 0
            a.page = "PRESET LOAD"
            save_state(out, "preset-load-empty", a, surface, renderer)
            a.root = saved_root
            a.open_preset_load("GROUP")
            save_state(out, "preset-load-group", a, surface, renderer)
            a.open_preset_load("SOUND")
            a.confirm("REPLACE SOUND?", lambda: None, "PRESET LOAD")
            save_state(out, "preset-confirm", a, surface, renderer)
            a.confirmation = None
            a.page = "PRESET LOAD"
            a.message = "INVALID PRESET"
            save_state(out, "preset-error", a, surface, renderer)
            a.message = ""
            a.page = "PAD"

            # 0174: PAD sound settings (sound scope, OUTPUT page).
            a.page = "PAD"
            a.control_level = 2
            a.channel_page = 0
            a.channel_field = 0
            a.pad = 0
            save_state(out, "pad-settings", a, surface, renderer)
            a.control_level = 0

            # 0176: STEP states
            a.page = "STEP"
            a.pattern = 0
            a.pad = 0
            a.playing = False
            a.recording = False
            a.bank = 0
            save_state(out, "step", a, surface, renderer)
            a.bank = 1
            save_state(out, "step-banked", a, surface, renderer)
            a.bank = 0
            a.pattern = 1
            save_state(out, "step-empty", a, surface, renderer)
            a.pattern = 0
            a.playing = False
            a.recording = True
            a.clock_phase = -1
            save_state(out, "recording-armed", a, surface, renderer)
            a.playing = True
            a.recording = True
            a.clock_phase = 144
            save_state(out, "recording", a, surface, renderer)
            a.playing = False
            a.recording = False
            a.clock_phase = 96

            # 0177: event and pattern grid
            a.page = "EVENT"
            a.event_step = 0
            a.event_field = 0
            save_state(out, "event-step", a, surface, renderer)
            a.event_field = 1
            save_state(out, "event-velocity", a, surface, renderer)
            a.event_field = 2
            save_state(out, "event", a, surface, renderer)
            a.page = "PATTERN GRID"
            a.grid_step = 0
            a.grid_notes = False
            a.grid_selected = set()
            a.grid_follow = False
            a.ensure_grid_view()
            save_state(out, "pattern-grid", a, surface, renderer)
            a.grid_notes = True
            a.grid_note = 36
            a.ensure_grid_view()
            save_state(out, "pattern-grid-pitch", a, surface, renderer)
            a.confirm("DELETE SELECTED?", lambda: None, "PATTERN GRID")
            save_state(out, "pattern-grid-confirm", a, surface, renderer)
            a.confirmation = None
            a.page = "PATTERN GRID"

            # 0180: project / confirm / saved / error messages
            a.page = "PROJECT"
            a.message = "PROJECT SAVED"
            save_state(out, "project-saved", a, surface, renderer)
            a.message = "AUTOSAVE FAILED"
            save_state(out, "project-error", a, surface, renderer)
            a.message = ""
            a.button("CONFIRM", False) if False else None
            a.confirm("DELETE FIRST BEAT?", lambda: None, "PROJECT")
            save_state(out, "confirm", a, surface, renderer)
        finally:
            renderer.close()
    (out / "README.md").write_text(
        "# Controller core golden frames\n\n"
        "Generated by `fixtures/generate_controller.py` from the read-only original Machinista\n"
        "checkout (`app/mk2_display.py`, Fokus V2 renderer). Each state has a `ScreenState` JSON\n"
        "snapshot and two 256x64 raw frames (`-left.bin`, `-right.bin`; 0/1 pixels, row-major).\n"
        "The Rust golden test renders the JSON snapshot with `machinista_controller::mk2::screens`\n"
        "and compares both frames byte for byte.\n"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
