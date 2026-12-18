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
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
