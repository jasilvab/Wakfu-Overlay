#!/usr/bin/env python3
"""Descarga a assets/img/ los iconos de clases, monstruos y objetos desde los servidores
públicos de Ankama (los mismos que usa su enciclopedia). No toca el juego ni sus archivos.

Se ejecuta una vez, y otra cuando salga contenido nuevo. El overlay y la app solo leen
esa carpeta: mientras juegas no se conectan a nada. Lo que ya está descargado se salta.

    python3 tools/descargar_imagenes.py                    # todo
    python3 tools/descargar_imagenes.py --solo clases,monstruos

Qué guarda:
    assets/img/clases/<breed>.png       cara de cada clase (78×78), breed = número del log
    assets/img/monstruos/<gfx>.png      cada monstruo (200×200); el nombre → gfx está en data/monstruos.txt
    assets/img/objetos/<gfx>.png        cada objeto (64×64); assets/img/objetos.json da objeto → gfx
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "img")
UA = {"User-Agent": "wakfu-overlay/0.1 (herramienta personal)"}

CLASS_SPRITE = "https://static.ankama.com/wakfu/ng/modules/mmorpg/encyclopedia/breeds/assets/icons/big.png"
# Posición de cada clase en ese sprite (columna x, fila y), tomada de la hoja de estilos de la enciclopedia.
CLASS_POS = {1: (80, 0), 2: (80, 567), 3: (80, 648), 4: (80, 729), 5: (80, 810), 6: (80, 891), 7: (80, 972),
             8: (80, 1053), 9: (80, 1134), 10: (80, 81), 11: (80, 162), 12: (80, 243), 13: (80, 324),
             14: (80, 405), 15: (80, 1376), 16: (80, 486), 18: (80, 1214), 19: (80, 1294), 20: (0, 0)}
CLASS_SIZE = 78
MONSTER_URL = "https://static.ankama.com/wakfu/portal/game/monster/200/{}.png"
ITEM_URL = "https://static.ankama.com/wakfu/portal/game/item/64/{}.png"
GAMEDATA = "https://wakfu.cdn.ankama.com/gamedata/"


def get(url: str, timeout: int = 30) -> bytes:
    with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=timeout) as r:
        return r.read()


def save(path: str, data: bytes):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = path + ".part"
    with open(tmp, "wb") as fh:
        fh.write(data)
    os.replace(tmp, path)


def fetch_many(jobs: list[tuple[str, str]], threads: int, label: str):
    """jobs = [(url, ruta)]; salta las que ya existen."""
    todo = [(u, p) for u, p in jobs if not os.path.exists(p)]
    print(f"{label}: {len(jobs) - len(todo)} ya estaban, faltan {len(todo)}", file=sys.stderr)
    fails = []

    def one(job):
        url, path = job
        for attempt in range(3):
            try:
                save(path, get(url))
                return None
            except Exception as ex:  # noqa: BLE001
                if getattr(ex, "code", None) in (403, 404):
                    return url  # no existe esa imagen
                time.sleep(1 + attempt)
        return url

    done = 0
    with ThreadPoolExecutor(max_workers=threads) as ex:
        for bad in ex.map(one, todo):
            done += 1
            if bad:
                fails.append(bad)
            if done % 200 == 0:
                print(f"  {done}/{len(todo)}", file=sys.stderr)
    if fails:
        print(f"  {len(fails)} sin imagen (se mostrarán con iniciales)", file=sys.stderr)


def classes():
    from PyQt6.QtGui import QImage
    sprite = QImage.fromData(get(CLASS_SPRITE))
    if sprite.isNull():
        raise SystemExit("No pude leer el sprite de clases")
    for breed, (x, y) in CLASS_POS.items():
        path = os.path.join(OUT, "clases", f"{breed}.png")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        sprite.copy(x, y, CLASS_SIZE, CLASS_SIZE).save(path)
    print(f"clases: {len(CLASS_POS)} iconos", file=sys.stderr)


def monsters(threads: int):
    sys.path.insert(0, ROOT)
    from wakfu_overlay.images import load_monsters
    gfx = sorted({m["gfx"] for m in load_monsters().values() if m["gfx"] > 1000})
    fetch_many([(MONSTER_URL.format(g), os.path.join(OUT, "monstruos", f"{g}.png")) for g in gfx], threads, "monstruos")


def items(threads: int):
    version = json.loads(get(GAMEDATA + "config.json"))["version"]
    data = json.loads(get(GAMEDATA + f"{version}/items.json", timeout=120))
    index = {}
    for it in data:
        d = it["definition"]["item"]
        g = (d.get("graphicParameters") or {}).get("gfxId")
        if g:
            index[str(d["id"])] = g
    save(os.path.join(OUT, "objetos.json"), json.dumps({"version": version, "gfx": index}, separators=(",", ":")).encode())
    gfx = sorted(set(index.values()))
    fetch_many([(ITEM_URL.format(g), os.path.join(OUT, "objetos", f"{g}.png")) for g in gfx], threads, f"objetos ({version})")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--solo", default="clases,monstruos,objetos", help="qué descargar, separado por comas")
    ap.add_argument("--hilos", type=int, default=8, help="descargas a la vez (por defecto 8)")
    args = ap.parse_args()
    what = {w.strip() for w in args.solo.split(",")}
    if "clases" in what:
        classes()
    if "monstruos" in what:
        monsters(args.hilos)
    if "objetos" in what:
        items(args.hilos)
    print(f"Listo: {OUT}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
