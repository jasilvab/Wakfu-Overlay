"""Lectura de los logs del juego en modo SOLO LECTURA.

Los archivos se abren con os.O_RDONLY, se lee lo nuevo y se cierran en cada
lectura: nunca se escriben ni se mantienen abiertos (así no se interfiere con
la rotación wakfu.log -> wakfu.log.1 -> wakfu.log.2 que hace el juego).
"""

from __future__ import annotations

import glob
import os
import sys
from typing import Callable


def default_log_dir() -> str:
    if sys.platform.startswith("win"):
        base = os.environ.get("APPDATA", os.path.expanduser("~\\AppData\\Roaming"))
        return os.path.join(base, "zaap", "gamesLogs", "wakfu", "logs")
    if sys.platform == "darwin":
        return os.path.expanduser("~/Library/Application Support/zaap/gamesLogs/wakfu/logs")
    return os.path.expanduser("~/.config/zaap/gamesLogs/wakfu/logs")


def read_only_chunk(path: str, offset: int, max_bytes: int = 8 * 1024 * 1024) -> bytes:
    fd = os.open(path, os.O_RDONLY | getattr(os, "O_BINARY", 0))
    try:
        os.lseek(fd, offset, os.SEEK_SET)
        out, left = [], max_bytes
        while left > 0:
            b = os.read(fd, min(left, 1 << 20))
            if not b:
                break
            out.append(b)
            left -= len(b)
        return b"".join(out)
    finally:
        os.close(fd)


class TrackedFile:
    """Archivo identificado por inode: sigue leyéndolo aunque el juego lo renombre."""

    def __init__(self, ino: int, path: str, start: int, sink: Callable[[str], None]):
        self.ino, self.path, self.pos, self.buf, self.sink = ino, path, start, b"", sink

    def poll(self) -> int:
        try:
            size = os.stat(self.path).st_size
        except OSError:
            return 0
        if size < self.pos:  # truncado
            self.pos, self.buf = 0, b""
        if size == self.pos:
            return 0
        data = read_only_chunk(self.path, self.pos)
        self.pos += len(data)
        lines = (self.buf + data).split(b"\n")
        self.buf = lines.pop()  # la última puede estar a medio escribir
        for raw in lines:
            self.sink(raw.decode("utf-8", errors="replace").rstrip("\r"))
        return len(lines)


class LogWatcher:
    """Vigila wakfu.log y sus rotaciones; cada archivo (inode) alimenta su propio parser,
    porque con varios clientes abiertos cada uno puede estar escribiendo en un archivo distinto."""

    def __init__(self, target: str, make_sink: Callable[[int], Callable[[str], None]], from_start: bool):
        if os.path.isdir(target):
            self.dir, self.base = target, "wakfu.log"
        else:
            self.dir, self.base = os.path.dirname(target) or ".", os.path.basename(target)
        self.make_sink = make_sink
        self.from_start = from_start
        self.files: dict[int, TrackedFile] = {}
        self.first = True

    def _candidates(self) -> list[str]:
        exact = os.path.join(self.dir, self.base)
        paths = [p for p in glob.glob(glob.escape(exact) + ".[0-9]*") + [exact] if os.path.isfile(p)]
        return sorted(paths, key=lambda p: os.stat(p).st_mtime)  # el más antiguo primero

    def poll(self) -> int:
        seen: dict[int, str] = {}
        for p in self._candidates():
            try:
                seen[os.stat(p).st_ino] = p
            except OSError:
                pass
        n = 0
        for ino, path in seen.items():
            tf = self.files.get(ino)
            if tf is None:
                start = os.stat(path).st_size if (self.first and not self.from_start) else 0
                tf = self.files[ino] = TrackedFile(ino, path, start, self.make_sink(ino))
            tf.path = path
            n += tf.poll()
        for ino in [i for i in self.files if i not in seen]:
            del self.files[ino]
        self.first = False
        return n

    def watched(self) -> list[str]:
        return [tf.path for tf in self.files.values()]
