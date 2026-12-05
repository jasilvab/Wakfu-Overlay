#!/usr/bin/env python3
"""Lee los logs del juego (SOLO LECTURA) y prepara las pasadas detectadas para la app.

Imprime un JSON con los combates (quién, contra qué monstruos, botín de lágrimas,
fichas y cofres), las misiones iniciadas y completadas, las entregas y las subidas
de nivel. Pégalo en la app, en Mazmorras › Detectadas del log: allí se cruza con el
catálogo de mazmorras y te propone cada pasada para que la confirmes.

    python3 tools/detectar_pasadas.py                      # todo lo que haya en los logs
    python3 tools/detectar_pasadas.py --desde 2026-11-10   # desde esa fecha
    python3 tools/detectar_pasadas.py -o pasadas.json      # a un archivo
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from wakfu_overlay.logs import default_log_dir  # noqa: E402
from wakfu_overlay.pasadas import detect  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--log", default=default_log_dir(), help="carpeta de logs del juego")
    ap.add_argument("--desde", help="fecha mínima, AAAA-MM-DD")
    ap.add_argument("-o", "--salida", help="archivo JSON de salida (por defecto: la terminal)")
    args = ap.parse_args()
    if not os.path.isdir(args.log):
        print(f"No encuentro la carpeta de logs: {args.log}", file=sys.stderr)
        return 1
    since = dt.date.fromisoformat(args.desde) if args.desde else None
    data = detect(args.log, since)
    text = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    if args.salida:
        with open(args.salida, "w", encoding="utf-8") as fh:
            fh.write(text)
        print(f"{len(data['fights'])} combates, {len(data['quests'])} misiones -> {args.salida}", file=sys.stderr)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
