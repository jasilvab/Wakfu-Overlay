#!/usr/bin/env python3
"""Importa una build pública de Wakfuli y la deja lista para pegar en la app.

    python3 tools/import_wakfuli.py https://wakfuli.com/builder/<id>
    python3 tools/import_wakfuli.py https://wakfuli.com/builder/<id> -o build.json

Hace UNA petición a Wakfuli (la misma que hace su página al abrir la build).
Copia lo que imprime y pégalo en la app: Builds y combos › Importar de Wakfuli.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.error

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from wakfu_overlay.wakfuli import fetch_build, normalize  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("enlace", help="enlace de la build en wakfuli.com")
    ap.add_argument("--idioma", default="es", help="idioma de los nombres: es, fr, en, pt (por defecto es)")
    ap.add_argument("-o", "--salida", help="guardar el JSON en este archivo en vez de imprimirlo")
    args = ap.parse_args()
    try:
        build = normalize(fetch_build(args.enlace, lang=args.idioma), link=args.enlace)
    except ValueError as ex:
        print(ex, file=sys.stderr)
        return 2
    except urllib.error.HTTPError as ex:
        msg = "Esa build no existe o es privada." if ex.code in (403, 404) else f"Wakfuli respondió con el error {ex.code}."
        print(msg, file=sys.stderr)
        return 1
    except urllib.error.URLError as ex:
        print(f"No se pudo conectar con Wakfuli: {ex.reason}", file=sys.stderr)
        return 1
    text = json.dumps(build, ensure_ascii=False, indent=2)
    if args.salida:
        with open(args.salida, "w", encoding="utf-8") as fh:
            fh.write(text)
        print(f"Guardada «{build['name']}» ({build['cls']} {build['level']}, {len(build['items'])} objetos) en {args.salida}",
              file=sys.stderr)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
