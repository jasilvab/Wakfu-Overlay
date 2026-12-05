#!/usr/bin/env python3
"""Exporta los combates leídos de los logs a JSON (el formato que usa la app).

Solo LEE los logs del juego; el JSON se escribe donde tú digas (por defecto, a la terminal).

    python3 tools/export_fights.py                 # imprime el JSON
    python3 tools/export_fights.py -o combates.json
"""

from __future__ import annotations

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from wakfu_overlay.logs import LogWatcher, default_log_dir  # noqa: E402
from wakfu_overlay.model import TABS, History  # noqa: E402
from wakfu_overlay.parser import Parser  # noqa: E402


def export(log_path: str) -> list[dict]:
    history = History()
    LogWatcher(log_path, lambda ino: Parser(history, source=ino).feed, from_start=True).poll()
    out = []
    for f in history.visible():
        if not f.allies:  # el log empezó a mitad del combate: sin aliados no hay datos fiables
            continue
        tabs = {}
        for key, _ in TABS:
            rows = []
            for actor, val, sources in f.rows(key, allies_only=True):
                spells = []
                for label, e in sorted(sources.items(), key=lambda kv: kv[1].value, reverse=True)[:8]:
                    el = max(e.elements, key=e.elements.get) if e.elements else "neutral"
                    spells.append([label, e.value, el, e.hits, e.crits])
                rows.append({"name": actor, "cls": f.class_of(actor) or "", "v": val,
                             "turns": f.turns.get(actor, 0), "spells": spells})
            tabs[key] = rows
        out.append({
            "id": f"f{f.fight_id}", "fightId": str(f.fight_id),
            "time": (f.first_ts or "")[:5], "dur": f"{f.elapsed // 60}:{f.elapsed % 60:02d}",
            "allies": sorted(f.allies), "tabs": tabs,
        })
    for i, f in enumerate(out, 1):
        f["n"] = i
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--log", default=default_log_dir())
    ap.add_argument("-o", "--salida", help="archivo JSON de salida (por defecto: la terminal)")
    args = ap.parse_args()
    data = json.dumps(export(args.log), ensure_ascii=False, indent=2)
    if args.salida:
        with open(args.salida, "w", encoding="utf-8") as fh:
            fh.write(data)
    else:
        print(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
