"""Punto de entrada:  python3 -m wakfu_overlay  [--resumen] [--log RUTA] ..."""

from __future__ import annotations

import argparse
import os
import sys

from .logs import LogWatcher, default_log_dir
from .model import TABS, History
from .parser import Parser


def fmt_num(n: int) -> str:
    return f"{n:,}".replace(",", ".")


def fmt_dur(sec: int) -> str:
    return f"{sec // 60}:{sec % 60:02d}"


def print_summary(history: History, allies_only: bool):
    fights = history.visible()
    if not fights:
        print("No se encontraron combates en los logs.")
        return
    for i, f in enumerate(fights, 1):
        estado = "terminado" if f.ended else "en curso"
        multi = f"  ({f.clients} clientes)" if f.clients > 1 else ""
        print(f"\n═══ Combate {i}/{len(fights)}  id={f.fight_id or '?'}  {f.first_ts or ''}  "
              f"duración {fmt_dur(f.elapsed)}  ({estado}){multi}")
        if f.allies:
            print("    Aliados:", ", ".join(f"{a} [{f.class_of(a) or '?'}]" for a in sorted(f.allies)))
        for key, title in TABS:
            rows = f.rows(key, allies_only)
            if not rows:
                continue
            total = sum(r[1] for r in rows) or 1
            print(f"  ─ {title}")
            for actor, val, sources in rows[:8]:
                top = sorted(sources.items(), key=lambda kv: kv[1].value, reverse=True)[:3]
                det = ", ".join(f"{k} {fmt_num(e.value)}" for k, e in top)
                print(f"    {actor:<22} {fmt_num(val):>9} {100 * val / total:5.1f}%   [{det}]")


def main() -> int:
    ap = argparse.ArgumentParser(prog="wakfu_overlay",
                                 description="Medidor de combate para Wakfu (solo lee los logs del juego).")
    ap.add_argument("--log", default=default_log_dir(), help="carpeta de logs o ruta a wakfu.log (por defecto: %(default)s)")
    ap.add_argument("--resumen", action="store_true", help="sin ventana: imprimir los combates encontrados")
    ap.add_argument("--solo-nuevos", action="store_true", help="ignorar lo que ya hay en los logs al arrancar")
    ap.add_argument("--todos", action="store_true", help="mostrar también monstruos, no solo aliados")
    ap.add_argument("--opacidad", type=float, default=0.92)
    ap.add_argument("--intervalo", type=int, default=300, help="ms entre lecturas (por defecto 300)")
    ap.add_argument("--wayland", action="store_true", help="usar Wayland nativo en vez de XWayland")
    ap.add_argument("--editar", action="store_true", help="abrir directamente en «Editar diseño»")
    ap.add_argument("--captura", help=argparse.SUPPRESS)  # pruebas: guarda una imagen de los módulos y sale
    ap.add_argument("--captura-combate", type=int, help=argparse.SUPPRESS)
    ap.add_argument("--captura-pestana", help=argparse.SUPPRESS)
    ap.add_argument("--captura-detalle", action="store_true", help=argparse.SUPPRESS)
    ap.add_argument("--captura-fondo", help=argparse.SUPPRESS)
    args = ap.parse_args()

    if not os.path.exists(args.log):
        print(f"No encuentro los logs en: {args.log}\nUsa --log para indicar la carpeta.", file=sys.stderr)
        return 1

    history = History()
    watcher = LogWatcher(args.log, lambda ino: Parser(history, source=ino).feed, from_start=not args.solo_nuevos)

    if args.resumen:
        watcher.poll()
        print_summary(history, allies_only=not args.todos)
        return 0

    if sys.platform.startswith("linux") and not args.wayland and os.environ.get("WAYLAND_DISPLAY"):
        os.environ.setdefault("QT_QPA_PLATFORM", "xcb")  # "siempre encima" fiable sobre Wakfu (XWayland)
    try:
        from .ui import run_gui
    except ImportError as ex:
        print(f"Falta PyQt6 ({ex}). Instálalo con: pip install PyQt6  (Arch: sudo pacman -S python-pyqt6)",
              file=sys.stderr)
        return 1
    return run_gui(watcher, history, args.intervalo, max(0.2, min(1.0, args.opacidad)), not args.todos,
                   screenshot=args.captura, edit=args.editar, fight_index=args.captura_combate,
                   tab=args.captura_pestana, expand_first=args.captura_detalle, background=args.captura_fondo)


if __name__ == "__main__":
    sys.exit(main())
