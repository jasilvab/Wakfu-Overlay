"""Modelo de un combate y del historial de combates (solo en memoria)."""

from __future__ import annotations

from collections import defaultdict

from .data import BREEDS

# clave interna -> título en la interfaz
TABS = [("dano", "Daño"), ("curas", "Curas"), ("armadura", "Armadura"), ("tanqueo", "Tanqueo")]
UNATTRIBUTED = "Sin atribuir"


def ts_seconds(ts: str) -> int:
    h, m, s = ts.split(":")
    return int(h) * 3600 + int(m) * 60 + int(s)


class Entry:
    """Un hechizo/fuente dentro del desglose de un personaje."""
    __slots__ = ("value", "hits", "crits", "elements")

    def __init__(self):
        self.value = 0
        self.hits = 0
        self.crits = 0
        self.elements: dict[str, int] = defaultdict(int)


class Fight:
    _counter = 0

    def __init__(self, source, fight_id: str | None = None):
        Fight._counter += 1
        self.seq = Fight._counter
        self.activity = self.seq
        self.source = source
        self.fight_id = fight_id
        self.ended = False
        self.duplicate = False
        self.first_ts: str | None = None
        self.last_ts: str | None = None
        self.elapsed = 0
        self.allies: set[str] = set()
        self.ai: set[str] = set()
        self.obstacles: set[str] = set()
        self.breed: dict[str, int] = {}
        self.summons: dict[str, str] = {}
        self.turns: dict[str, int] = defaultdict(int)
        self.clients = 1  # cuántos clientes del juego escriben este combate en el mismo archivo
        # stats[tab][actor][fuente] -> Entry
        self.stats = {k: defaultdict(lambda: defaultdict(Entry)) for k, _ in TABS}

    # ── equipos ──────────────────────────────────────────────────────────────
    def owner_of(self, name: str) -> str:
        for _ in range(5):
            nxt = self.summons.get(name)
            if not nxt or nxt == name:
                break
            name = nxt
        return name

    def team(self, name: str) -> str | None:
        o = self.owner_of(name)
        if o in self.allies:
            return "A"
        if o in self.ai or name in self.ai:
            return "E"
        return None

    def same_team(self, a: str, b: str) -> bool:
        ta, tb = self.team(a), self.team(b)
        return ta is not None and ta == tb

    def monsters(self) -> list[str]:
        """Monstruos del combate (sin balizas ni invocaciones), en orden de daño recibido."""
        tank = self.stats["tanqueo"]
        names = [n for n in self.ai if n not in self.obstacles and n not in self.summons]
        return sorted(names, key=lambda n: -sum(e.value for e in tank.get(n, {}).values()))

    def received(self, name: str) -> int:
        return sum(e.value for e in self.stats["tanqueo"].get(name, {}).values())

    def dealt(self, name: str) -> int:
        return sum(e.value for e in self.stats["dano"].get(name, {}).values())

    def known_names(self) -> set[str]:
        return self.allies | self.ai | set(self.summons)

    def class_of(self, name: str) -> str | None:
        b = self.breed.get(name)
        return BREEDS.get(b) if b is not None else None

    # ── datos ────────────────────────────────────────────────────────────────
    def touch(self, ts: str | None):
        Fight._counter += 1
        self.activity = Fight._counter
        if not ts:
            return
        if self.first_ts is None:
            self.first_ts = ts
        elif self.last_ts:
            d = ts_seconds(ts) - ts_seconds(self.last_ts)
            if d < -43200:
                d += 86400  # pasó la medianoche
            if 0 <= d < 3600:
                self.elapsed += d
        self.last_ts = ts

    def add(self, tab: str, actor: str, source: str, value: int, element: str | None = None, crit=False):
        e = self.stats[tab][actor][source]
        e.value += value
        e.hits += 1
        e.crits += 1 if crit else 0
        if element:
            e.elements[element] += value

    def rows(self, tab: str, allies_only: bool):
        """[(actor, total, {fuente: Entry})] ordenado de mayor a menor."""
        out = []
        filt = allies_only and bool(self.allies)
        for actor, sources in self.stats[tab].items():
            if filt and self.team(actor) != "A":
                continue
            total = sum(e.value for e in sources.values())
            if total > 0:
                out.append((actor, total, sources))
        out.sort(key=lambda r: r[1], reverse=True)
        return out

    def is_empty(self) -> bool:
        return not any(self.stats[k] for k, _ in TABS)


class History:
    def __init__(self, keep: int = 30):
        self.keep = keep
        self.fights: list[Fight] = []

    def new_fight(self, source, fight_id=None) -> Fight:
        f = Fight(source, fight_id)
        self.fights.append(f)
        v = self.visible()
        if len(v) > self.keep:
            drop = {id(x) for x in v[: len(v) - self.keep]}
            self.fights = [x for x in self.fights if id(x) not in drop]
        return f

    def visible(self) -> list[Fight]:
        return sorted((f for f in self.fights if not f.duplicate and not f.is_empty()), key=lambda f: f.seq)

    def latest(self) -> Fight | None:
        v = self.visible()
        return max(v, key=lambda f: f.activity) if v else None

    def claim_id(self, fight: Fight, fight_id: str):
        """El mismo combate registrado por otro cliente en otro archivo se marca como duplicado."""
        fight.fight_id = fight_id
        for f in self.fights:
            if f is not fight and f.fight_id == fight_id and f.source != fight.source:
                fight.duplicate = True
                return

    def adopt_open_fight(self, source, names: set[str]) -> Fight | None:
        """Tras una rotación del log a mitad de combate, continuar el combate que ya estaba abierto."""
        best = None
        for f in self.fights:
            if f.source != source and not f.ended and not f.duplicate and (f.known_names() & names):
                if best is None or f.activity > best.activity:
                    best = f
        return best
