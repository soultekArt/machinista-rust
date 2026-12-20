#!/usr/bin/env python3
"""Generate the 96-PPQ timing/groove fixture from the original oracle (ticket 0154).

Usage:
    MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_seq.py
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = Path(os.environ.get("MACHINISTA_ORACLE", "/home/riban/Apps/machinista"))
sys.path.insert(0, str(ORACLE))

from app.groove import settings, shifted  # noqa: E402


def position(tick, length, project, group, pad, swing):
    value = tick
    value = shifted(value, length, settings(project, swing))
    value = shifted(value, length, settings(group, 0))
    value = shifted(value, length, settings(pad, 0))
    return value


def main() -> int:
    configs = [
        (0, {}, {}, {}, [0, 12, 24, 36, 48, 72, 96, 120, 192, 383], 384),
        (
            25,
            {"groove": {"amount": 40, "cycle": "1/8", "invert": False}},
            {},
            {},
            [0, 12, 24, 36, 48, 72, 96, 120, 192, 383],
            384,
        ),
        (
            12,
            {"groove": {"amount": 50, "cycle": "1/16", "invert": True}},
            {"groove": {"amount": 30, "cycle": "1/8", "invert": False}},
            {"groove": {"amount": 20, "cycle": "1/16", "invert": True}},
            [0, 3, 6, 9, 12, 20, 36, 48, 95, 383],
            384,
        ),
        (
            0,
            {},
            {"groove": {"amount": 75, "cycle": "1/4", "invert": False}},
            {},
            [0, 12, 24, 48, 96, 192, 383],
            384,
        ),
    ]
    cases = []
    for swing, project, group, pad, ticks, length in configs:
        cases.append(
            {
                "swing": swing,
                "project": project,
                "group": group,
                "pad": pad,
                "length": length,
                "ticks": ticks,
                "positions": [
                    position(tick, length, project, group, pad, swing) for tick in ticks
                ],
            }
        )
    data = {
        "ppq": 96,
        "step_base": 24,
        "rates": {
            "1/1": 384,
            "1/2": 192,
            "1/4": 96,
            "1/8": 48,
            "1/16": 24,
            "1/32": 12,
            "1/64": 6,
            "1/4T": 64,
            "1/8T": 32,
            "1/16T": 16,
            "1/32T": 8,
        },
        "cases": cases,
    }
    path = HERE / "seq" / "timing-groove.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")
    print(f"wrote {path.relative_to(HERE.parent)} ({len(cases)} cases)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
