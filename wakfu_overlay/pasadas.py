"""Detecta, a partir de los logs (SOLO LECTURA), lo necesario para proponer pasadas.

No decide nada por su cuenta: junta los hechos que el juego deja escritos y la app
los cruza con su catálogo para proponerte cada pasada, que tú confirmas o corriges.

Lo que se saca de los logs:
- wakfu.log: cada combate con su fightId, hora de inicio y fin, los personajes
  (isControlledByAI=false) y los monstruos (isControlledByAI=true, sin obstáculo).
- wakfu_chat.log: misiones iniciadas y completadas ("La misión Caza de los jefes,
  96 a 110 ha comenzado", "Has completado con éxito la misión Recolección de
  lágrimas"), botín relevante al terminar cada combate (lágrimas de Ogrest, fichas,
  cofres de mazmorra), entregas ("Has perdido 22x Lágrima de Ogrest") y subidas
  de nivel ("Silvass ha ganado un nivel, (total: 109)").

Lo que NO está en los logs: la fecha (solo la hora), la estasis, si fue modulado,
y de qué personaje es cada mensaje de botín o de misión (con héroes, cada mensaje
se repite una vez por personaje, sin nombre).
"""

from __future__ import annotations

import datetime as dt
import glob
import os
import re

from .logs import read_only_chunk

RE_LOG = re.compile(r"^\s*[A-Z]+\s+(\d{1,2}):(\d{2}):(\d{2}),\d+\s+\[[^\]]*\]\s+\([^)]*\)\s+-\s+(.*)$")
RE_CHAT = re.compile(r"^(\d{1,2}):(\d{2}):(\d{2}),\d+\s+-\s+(.*)$")
RE_CREATE = re.compile(r"^CREATION DU COMBAT")
RE_JOIN = re.compile(r"fightId=(-?\d+) (.+?) breed : (-?\d+) \[(-?\d+)\] isControlledByAI=(true|false) obstacleId : (-?\d+)")
RE_END = re.compile(r"\[FIGHT\] End fight with id (-?\d+)")
RE_BODY = re.compile(r"^\[([^\]]+)\]\s?(.*)$")

RE_QUEST_START = re.compile(r"^(?:La misión|La quête|The quest|A missão) (.+?) (?:ha comenzado|a commencé|has started|começou)\.?$")
RE_QUEST_DONE = re.compile(r"^(?:Has completado con éxito la misión|Vous avez terminé avec succès la quête|You have successfully completed the quest) (.+?)\.?$")
RE_LOOT = re.compile(r"^(?:Has recogido|Vous avez ramassé|You have picked up|Você coletou) (\d+)x (.+?)\s*\.?$")
RE_LOST = re.compile(r"^(?:Has perdido|Vous avez perdu|You have lost|Você perdeu) (\d+)x (.+?)\s*\.?$")
RE_LEVEL = re.compile(r"^(.+?) (?:ha ganado un nivel|a gagné un niveau|has gained a level), \((?:total|total ?): (\d+)\)")
RE_HUNT_RANGE = re.compile(r"^(?:Caza de los jefes|Chasse aux boss|Boss Hunt)[ ,:]+(\d+) (?:a|à|to) (\d+)$", re.IGNORECASE)
RE_HUNT_BOSS = re.compile(r"^(?:Caza del jefe|Chasse au boss|Boss Hunt) ?: (.+)$", re.IGNORECASE)

# Botín que importa para las misiones; el resto se ignora.
TEARS = ("Lágrima de Ogrest", "Larme d'Ogrest", "Ogrest's Tear", "Lágrima de Ogrest")
TOKENS = re.compile(r"^(?:Ficha|Jeton|Token) ")
CHEST = re.compile(r"^(?:Cofre de|Coffre d|Chest of) ")

DAY_JUMP = 6 * 3600  # hacia atrás, un salto de hora de más de 6 h es un cambio de día
LOOT_BEFORE, LOOT_AFTER = 5, 25  # segundos alrededor del fin de un combate en que cae su botín
SAME_MSG = 3  # segundos: el mismo mensaje repetido es de varios personajes a la vez


def _files(log_dir: str, base: str) -> list[str]:
    paths = [p for p in glob.glob(os.path.join(log_dir, base + "*")) if re.search(re.escape(base) + r"(\.\d+)?$", p)]
    return sorted(paths, key=os.path.getmtime)


def dated_lines(path: str, pattern: re.Pattern) -> list[tuple[dt.datetime, str]]:
    """Lee el archivo y pone fecha a cada línea, hacia atrás desde la fecha de modificación."""
    raw = read_only_chunk(path, 0, max_bytes=64 * 1024 * 1024).decode("utf-8", "replace")
    stamped = []
    for line in raw.splitlines():
        m = pattern.match(line)
        if m:
            h, mi, s, body = int(m.group(1)), int(m.group(2)), int(m.group(3)), m.group(4)
            stamped.append((h * 3600 + mi * 60 + s, body))
    day = dt.datetime.fromtimestamp(os.path.getmtime(path)).date()
    out, later = [], None
    for secs, body in reversed(stamped):
        if later is not None and secs - later > DAY_JUMP:
            day -= dt.timedelta(days=1)
        later = secs
        out.append((dt.datetime.combine(day, dt.time()) + dt.timedelta(seconds=secs), body))
    out.reverse()
    return out


def read_fights(log_dir: str) -> list[dict]:
    fights: dict[str, dict] = {}
    for path in _files(log_dir, "wakfu.log"):
        for when, body in dated_lines(path, RE_LOG):
            m = RE_JOIN.search(body)
            if m:
                fid, name, breed, _eid, ai, obstacle = m.groups()
                f = fights.setdefault(fid, {"fightId": fid, "start": when, "end": None, "allies": {}, "monsters": []})
                f["start"] = min(f["start"], when)
                if ai == "false":
                    f["allies"][name] = int(breed)
                elif obstacle == "-1" and name not in f["monsters"]:
                    f["monsters"].append(name)
                continue
            m = RE_END.search(body)
            if m and m.group(1) in fights:
                f = fights[m.group(1)]
                f["end"] = max(f["end"], when) if f["end"] else when
    out = [f for f in fights.values() if f["allies"]]
    for f in out:
        f["end"] = f["end"] or f["start"]
    return sorted(out, key=lambda f: f["start"])


INFO_CHANNELS = ("Información (juego)", "Information (jeu)", "Information (game)", "Informação (jogo)")
HUNT_WINDOW = 18 * 3600  # una caza Modulox es del día: se mira lo de las últimas 18 h


def _info_lines(path: str) -> list[tuple[dt.datetime, str]]:
    out = []
    for when, body in dated_lines(path, RE_CHAT):
        m = RE_BODY.match(body)
        if m and m.group(1).startswith(INFO_CHANNELS):
            out.append((when, m.group(2).strip()))
    return out


def read_chat(log_dir: str) -> list[tuple[dt.datetime, str]]:
    lines = []
    for path in _files(log_dir, "wakfu_chat.log"):
        lines.extend(_info_lines(path))
    lines.sort(key=lambda x: x[0])
    return lines


def hunt_status(log_dir: str, now: dt.datetime | None = None) -> dict | None:
    """La caza Modulox en curso según el chat: franja, jefe y fichas recogidas desde que empezó.
    Solo lee wakfu_chat.log (el actual). None si no hay caza en las últimas horas."""
    path = os.path.join(log_dir, "wakfu_chat.log")
    if not os.path.isfile(path):
        return None
    now = now or dt.datetime.now()
    rng, boss, tokens = None, None, 0
    for when, text in _info_lines(path):
        if (now - when).total_seconds() > HUNT_WINDOW:
            continue
        if m := RE_QUEST_START.match(text):
            name = m.group(1)
            if r := RE_HUNT_RANGE.match(name):
                band = (int(r.group(1)), int(r.group(2)))
                if band != rng:
                    rng, boss, tokens = band, None, 0
            elif b := RE_HUNT_BOSS.match(name):
                boss = b.group(1).strip()
        elif rng and (m := RE_LOOT.match(text)) and TOKENS.match(m.group(2).strip()):
            tokens += int(m.group(1))
    if rng is None and boss is None:
        return None
    return {"min": rng[0] if rng else None, "max": rng[1] if rng else None, "boss": boss, "tokens": tokens}


def _collapse(events: list[dict], key, qty: bool = False) -> list[dict]:
    """Une el mismo mensaje repetido en pocos segundos (uno por personaje, aunque llegue intercalado
    con otros) y cuenta cuántos personajes fueron. Con qty, junta también las cantidades de cada uno."""
    out: list[dict] = []
    for e in events:
        same = next((o for o in reversed(out) if key(o) == key(e) and (e["at"] - o["at"]).total_seconds() <= SAME_MSG), None)
        if same:
            same["count"] += 1
            if qty:
                same["each"].append(e["qty"])
        else:
            out.append({**e, "count": 1, **({"each": [e["qty"]]} if qty else {})})
    return out


def detect(log_dir: str, since: dt.date | None = None) -> dict:
    fights = read_fights(log_dir)
    chat = read_chat(log_dir)
    if since:
        fights = [f for f in fights if f["start"].date() >= since]
        chat = [c for c in chat if c[0].date() >= since]

    quests, delivered, levels, loot = [], [], [], []
    for when, text in chat:
        if m := RE_QUEST_START.match(text):
            quests.append({"at": when, "event": "start", "name": m.group(1)})
        elif m := RE_QUEST_DONE.match(text):
            quests.append({"at": when, "event": "done", "name": m.group(1)})
        elif m := RE_LOOT.match(text):
            item = m.group(2).strip()
            if item in TEARS or TOKENS.match(item) or CHEST.match(item):
                loot.append((when, item, int(m.group(1))))
        elif m := RE_LOST.match(text):
            item = m.group(2).strip()
            if item in TEARS or TOKENS.match(item):
                delivered.append({"at": when, "item": item, "qty": int(m.group(1))})
        elif m := RE_LEVEL.match(text):
            levels.append({"at": when, "name": m.group(1).strip(), "level": int(m.group(2))})

    quests = _collapse(quests, lambda e: (e["event"], e["name"]))
    delivered = _collapse(delivered, lambda e: e["item"], qty=True)

    # El botín cae justo al terminar el combate: se lo asigna al combate que acaba más cerca.
    for f in fights:
        f["loot"] = {}
    for when, item, qty in loot:
        best = None
        for f in fights:
            gap = (when - f["end"]).total_seconds()
            if -LOOT_BEFORE <= gap <= LOOT_AFTER and (best is None or abs(gap) < abs((when - best["end"]).total_seconds())):
                best = f
        if best is not None:
            best["loot"][item] = best["loot"].get(item, 0) + qty

    # Caza Modulox activa en cada combate: la última "Caza de los jefes, A a B" y "Caza del jefe: X" de ese día.
    starts = [q for q in quests if q["event"] == "start"]
    for f in fights:
        f["hunt"] = None
        today = [q for q in starts if q["at"] <= f["start"] and q["at"].date() == f["start"].date()]
        rng = [RE_HUNT_RANGE.match(q["name"]) for q in today if RE_HUNT_RANGE.match(q["name"])]
        tgt = [RE_HUNT_BOSS.match(q["name"]) for q in today if RE_HUNT_BOSS.match(q["name"])]
        if rng or tgt:
            boss = tgt[-1].group(1).strip() if tgt else None
            f["hunt"] = {"min": int(rng[-1].group(1)) if rng else None, "max": int(rng[-1].group(2)) if rng else None,
                         "boss": boss, "inFight": bool(boss and boss in f["monsters"])}

    iso = lambda d: d.strftime("%Y-%m-%d")  # noqa: E731
    hm = lambda d: d.strftime("%H:%M")  # noqa: E731
    return {
        "source": "wakfu-log",
        "version": 1,
        "generated": dt.datetime.now().strftime("%Y-%m-%d %H:%M"),
        "fights": [{
            "fightId": f["fightId"], "date": iso(f["start"]), "start": hm(f["start"]), "end": hm(f["end"]),
            "allies": [{"name": n, "breed": b} for n, b in f["allies"].items()],
            "monsters": f["monsters"], "loot": f["loot"], "hunt": f["hunt"],
        } for f in fights],
        "quests": [{"date": iso(q["at"]), "time": hm(q["at"]), "event": q["event"], "name": q["name"], "count": q["count"]} for q in quests],
        "delivered": [{"date": iso(d["at"]), "time": hm(d["at"]), "item": d["item"], "qty": sum(d["each"]), "each": d["each"], "count": d["count"]} for d in delivered],
        "levels": [{"date": iso(lv["at"]), "time": hm(lv["at"]), "name": lv["name"], "level": lv["level"]} for lv in levels],
    }
