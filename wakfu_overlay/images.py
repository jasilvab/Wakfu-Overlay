"""Dónde están las imágenes descargadas (assets/img/) y qué imagen le toca a cada nombre.

Solo lee archivos del propio proyecto. Si una imagen no está, devuelve None y la interfaz
dibuja un círculo con iniciales. Las imágenes se bajan con tools/descargar_imagenes.py.
"""

from __future__ import annotations

import os
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
IMG = os.path.join(ROOT, "assets", "img")
MONSTERS_TXT = os.path.join(ROOT, "data", "monstruos.txt")


def norm(name: str) -> str:
    s = unicodedata.normalize("NFKD", name.strip().lower())
    return "".join(c for c in s if not unicodedata.combining(c)).replace("’", "'")


def load_monsters(path: str = MONSTERS_TXT) -> dict[str, dict]:
    """nombre normalizado -> {"name", "gfx", "level", "boss"}; si un nombre se repite, gana el de nivel más alto."""
    out: dict[str, dict] = {}
    try:
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except OSError:
        return out
    for line in lines:
        if not line or line.startswith("#"):
            continue
        parts = line.split("|")
        if len(parts) < 2 or not parts[0] or not parts[1].isdigit():
            continue
        lvl = int(parts[2]) if len(parts) > 2 and parts[2].isdigit() else 0
        m = {"name": parts[0], "gfx": int(parts[1]), "level": lvl, "boss": len(parts) > 3 and parts[3] == "J"}
        k = norm(parts[0])
        if k not in out or lvl > out[k]["level"]:
            out[k] = m
    return out


class Images:
    def __init__(self, root: str = IMG):
        self.root = root
        self.monsters = load_monsters()

    def _existing(self, *parts) -> str | None:
        p = os.path.join(self.root, *parts)
        return p if os.path.isfile(p) else None

    def class_icon(self, breed: int | None) -> str | None:
        return self._existing("clases", f"{breed}.png") if breed is not None else None

    def monster(self, name: str) -> str | None:
        m = self.monsters.get(norm(name))
        return self._existing("monstruos", f"{m['gfx']}.png") if m else None

    def is_boss(self, name: str) -> bool:
        m = self.monsters.get(norm(name))
        return bool(m and m["boss"])
