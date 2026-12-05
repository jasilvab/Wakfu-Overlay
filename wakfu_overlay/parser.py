"""Interpreta las líneas de wakfu.log y las convierte en datos de combate.

Cómo se atribuye cada número (la misma idea que usan Details Wakfu y Wakfu-Companion,
porque el log no dice quién hizo el daño, solo quién lo recibió):

  1. "X lanza el hechizo Y."  -> X pasa a ser el lanzador actual, Y el hechizo actual.
  2. "T: -N PdV (elemento) (Fuente)" -> si "Fuente" es un hechizo o estado que alguien
     aplicó antes (veneno, marca, glifo...), el daño es de quien lo aplicó; si no,
     del lanzador actual.
  3. "N segundos devueltos para el siguiente turno" -> fin de turno: se olvida el lanzador
     (así los efectos al inicio del turno siguiente no se le asignan por error).
  4. Las invocaciones ("X: Invoca un(a) Y") suman al invocador.
  5. "-N Armadura" en un objetivo es daño absorbido: cuenta como daño del atacante
     y como armadura absorbida (tanqueo) del objetivo.
  6. Aliados = personajes con isControlledByAI=false en las líneas "join the fight".
"""

from __future__ import annotations

import re
from collections import Counter

from .data import element_of, is_noise
from .model import UNATTRIBUTED, Fight, History

RE_LOG = re.compile(r"^\s*[A-Z]+\s+(\d{1,2}:\d{2}:\d{2}),\d+\s+\[[^\]]*\]\s+\([^)]*\)\s+-\s+(.*)$")
RE_CHAT = re.compile(r"^(\d{1,2}:\d{2}:\d{2}),\d+\s+-\s+(.*)$")
RE_CHANNEL = re.compile(r"^\[([^\]]+)\]\s?(.*)$")

RE_CREATE = re.compile(r"^CREATION DU COMBAT")
RE_JOIN = re.compile(r"fightId=(-?\d+) (.+?) breed : (-?\d+) \[(-?\d+)\] isControlledByAI=(true|false)(?: obstacleId : (-?\d+))?")
RE_END = re.compile(r"\[FIGHT\] End fight with id (-?\d+)")

NUM = r"(\d[\d.,   ]*?)"
RE_CAST = re.compile(
    r"^(.+?) (?:lanza el hechizo|lance le sort|casts the spell|casts|lança o feitiço|lança a magia) "
    r"(.+?)\.?\s*(\((?:Crítico|Critique|Critical|Critico|Crítica)\))?\s*$"
)
RE_HP = re.compile(rf"^(.+?): ([+-])\s?{NUM} (?:PdV|PV|HP)\b(.*)$")
RE_ARMOR = re.compile(rf"^(.+?): ([+-]?)\s?{NUM} (?:Armadura|Armure|Armor)\b(.*)$")
RE_SUMMON = re.compile(r"^(.+?): (?:Invoca un\(a\)|Invoque un\(e\)|Invoque|Summons a|Summons|Invoca um\(a\)) (.+?)\s*$")
RE_STATE = re.compile(r"^(.+?): (.+?) \((?:[+-]?\d+ )?(?:niv|nv|lvl|lv)\.?(?: ?\d+)?\)", re.IGNORECASE)
RE_TURN_END = re.compile(r"^\d+ (?:segundos?|secondes?|seconds?) ")
RE_FIGHT_OVER = re.compile(r"^(?:Combate terminado|El combate ha terminado|Combat terminé|Le combat est terminé|"
                           r"Fight over|Fight is over|Luta terminada|A luta terminou)")
RE_PARENS = re.compile(r"\(([^()]*)\)")
RE_ROMAN = re.compile(r"\s+(?:I{1,3}|IV|V|VI{0,3}|IX|X)$")

TANK_HP = "PdV perdidos"
TANK_ARMOR = "Armadura absorbida"


def to_int(s: str) -> int:
    d = re.sub(r"\D", "", s)
    return int(d) if d else 0


class Parser:
    def __init__(self, history: History, source=None):
        self.h = history
        self.source = source
        self.fight: Fight | None = None
        self.seen_creation = False
        self._reset_context()

    def _reset_context(self):
        self.caster: str | None = None
        self.spell: str | None = None
        self.crit = False
        self.turn_actor: str | None = None
        self.label_owner: dict[str, str] = {}
        self.join_count: Counter = Counter()
        self.dup: Counter = Counter()
        self.pending_armor = None

    # ── combate activo ───────────────────────────────────────────────────────
    def _start(self) -> Fight:
        self.fight = self.h.new_fight(self.source)
        self._reset_context()
        return self.fight

    def _active(self, names: set[str]) -> Fight | None:
        f = self.fight
        if f is not None and not f.ended:
            return f
        if self.seen_creation:
            return None  # combate terminado: esperar al siguiente "CREATION DU COMBAT"
        adopted = self.h.adopt_open_fight(self.source, {n for n in names if n})
        if adopted is not None:
            self.fight = adopted
            return adopted
        return self._start()

    def _crit_for(self, src: str | None) -> bool:
        """El crítico del lanzamiento solo vale para golpes de ese mismo hechizo."""
        return self.crit and (not src or RE_ROMAN.sub("", src) == self.spell)

    def _resolve(self, src: str | None) -> str:
        if src:
            who = self.label_owner.get(src) or self.label_owner.get(RE_ROMAN.sub("", src))
            if who:
                return who
        return self.caster or UNATTRIBUTED

    # ── entrada ──────────────────────────────────────────────────────────────
    def feed(self, line: str):
        m = RE_LOG.match(line) or RE_CHAT.match(line)
        if not m:
            return
        ts, msg = m.group(1), m.group(2)

        if RE_CREATE.match(msg):
            f = self.fight
            # con 2 clientes en el mismo archivo, la 2.ª creación es del mismo combate
            if f is None or f.ended or not f.is_empty():
                self._start()
            self.seen_creation = True
            return

        mj = RE_JOIN.search(msg)
        if mj:
            self._join(mj)
            return

        if RE_END.search(msg):
            if self.fight is not None:
                self.fight.ended = True
            return

        mc = RE_CHANNEL.match(msg)
        if not mc:
            return
        channel, body = mc.group(1), mc.group(2).strip()
        low = channel.lower()
        if "combat" not in low and "fight" not in low and "luta" not in low:
            return

        f = self.fight
        if f is not None and f.clients > 1:
            key = channel + "|" + body
            self.dup[key] += 1
            if (self.dup[key] - 1) % f.clients:
                return  # copia de la misma línea escrita por otro cliente
        self._combat(ts, body)

    def _join(self, mj):
        fid, name, breed, eid, ai = mj.group(1), mj.group(2), int(mj.group(3)), mj.group(4), mj.group(5) == "true"
        f = self.fight
        if f is None or f.ended or (f.fight_id and f.fight_id != fid):
            if f is not None and f.fight_id and f.fight_id != fid and not f.ended:
                f.ended = True
            f = self._start()
        if f.fight_id != fid:
            self.h.claim_id(f, fid)
        self.join_count[(fid, eid)] += 1
        f.clients = max(f.clients, self.join_count[(fid, eid)])
        if ai:
            if name not in f.allies:
                f.ai.add(name)
                if mj.group(6) not in (None, "-1"):
                    f.obstacles.add(name)  # balizas y otros objetos del mapa: no son monstruos
        else:
            f.allies.add(name)
            f.ai.discard(name)
            f.breed[name] = breed

    def _combat(self, ts: str, body: str):
        if RE_FIGHT_OVER.match(body):
            if self.fight is not None:
                self.fight.ended = True
            return

        if RE_TURN_END.match(body):
            self.caster = self.spell = self.turn_actor = None
            self.crit = False
            return

        m = RE_CAST.match(body)
        if m:
            who, spell = m.group(1).strip(), m.group(2).strip()
            f = self._active({who})
            if f is None:
                return
            f.touch(ts)
            self.caster, self.spell, self.crit = who, spell, bool(m.group(3))
            self.label_owner[spell] = who
            # un turno nuevo empieza cuando lanza alguien distinto al anterior
            owner = f.owner_of(who)
            if owner != self.turn_actor:
                f.turns[owner] += 1
                self.turn_actor = owner
            return

        m = RE_HP.match(body)
        if m:
            self._hp(ts, m.group(1).strip(), m.group(2), to_int(m.group(3)), m.group(4))
            return

        m = RE_ARMOR.match(body)
        if m:
            self._armor(ts, m.group(1).strip(), m.group(2), to_int(m.group(3)), m.group(4))
            return

        m = RE_SUMMON.match(body)
        if m:
            f = self._active({m.group(1).strip()})
            if f is not None:
                f.summons[m.group(2).strip()] = m.group(1).strip()
            return

        m = RE_STATE.match(body)
        if m and self.caster:
            self.label_owner[m.group(2).strip()] = self.caster

    def _split_tags(self, rest: str):
        parens = RE_PARENS.findall(rest)
        element = element_of(parens[0]) if parens else None
        sources = parens[1:] if element else parens
        src = next((p.strip() for p in sources if not is_noise(p)), None)
        return element, src

    def _hp(self, ts, target, sign, value, rest):
        element, src = self._split_tags(rest)

        # la línea "-0 PdV (elemento)" que sigue a un golpe en armadura da su elemento
        pa, self.pending_armor = self.pending_armor, None
        if pa and pa[0] == target and element:
            amount = pa[3]
            for entry in (pa[1], pa[2]):
                if entry is not None:
                    entry.elements[element] += amount

        if value <= 0:
            return
        caster = self._resolve(src)
        f = self._active({target, caster})
        if f is None:
            return
        f.touch(ts)
        owner = f.owner_of(caster)
        label = src or self.spell or "—"
        if caster != owner:
            label = f"{label} ({caster})"

        if sign == "-":
            f.add("tanqueo", target, TANK_HP, value, element)
            if owner != target and not f.same_team(owner, target):
                f.add("dano", owner, label, value, element, crit=self._crit_for(src))
        else:
            # un aliado no "cura" a un enemigo: es una mecánica propia del objetivo
            if f.team(owner) and f.team(target) and f.team(owner) != f.team(target):
                owner, label = target, "Mecánica / pasivo"
            f.add("curas", owner, label, value, element, crit=self._crit_for(src))

    def _armor(self, ts, target, sign, value, rest):
        if value <= 0:
            return
        _, src = self._split_tags(rest)
        if sign == "-":
            caster = self._resolve(src)
            f = self._active({target, caster})
            if f is None:
                return
            f.touch(ts)
            owner = f.owner_of(caster)
            label = src or self.spell or "—"
            if caster != owner:
                label = f"{label} ({caster})"
            tank = f.stats["tanqueo"][target][TANK_ARMOR]
            f.add("tanqueo", target, TANK_ARMOR, value)
            dmg = None
            if owner != target and not f.same_team(owner, target):
                f.add("dano", owner, label, value, crit=self._crit_for(src))
                dmg = f.stats["dano"][owner][label]
            self.pending_armor = (target, dmg, tank, value)
        else:
            caster = (self.label_owner.get(src) if src else None) or self.caster or target
            f = self._active({target, caster})
            if f is None:
                return
            f.touch(ts)
            f.add("armadura", f.owner_of(caster), src or self.spell or "—", value)
