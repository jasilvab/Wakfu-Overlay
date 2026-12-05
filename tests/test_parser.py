"""Pruebas del parser con líneas en el formato real de wakfu.log (cliente en español)."""

import unittest

from wakfu_overlay.model import History
from wakfu_overlay.parser import Parser


def L(ts: str, msg: str) -> str:
    """Una línea con el mismo formato que escribe el juego en wakfu.log."""
    return f" INFO {ts},100 [AWT-EventQueue-0] (aOb:174) - {msg}"


def C(ts: str, body: str) -> str:
    return L(ts, f"[Información (combate)] {body}")


def join(ts, fid, name, breed, eid, ai):
    return L(ts, f"[_FL_] fightId={fid} {name} breed : {breed} [{eid}] isControlledByAI={'true' if ai else 'false'} "
                 f"obstacleId : -1 join the fight at {{Point3 : (0, 0, 0)}}")


def run(lines):
    h = History()
    p = Parser(h, source=1)
    for line in lines:
        p.feed(line)
    return h


BASE = [
    L("10:00:00", "CREATION DU COMBAT"),
    join("10:00:00", 77, "Logolidas", 9, 7253219, False),
    join("10:00:00", 77, "Slumtank", 1, 10011347, False),
    join("10:00:00", 77, "Eskualo lancero", 4243, -17, True),
]


class ParserTests(unittest.TestCase):
    def test_damage_goes_to_last_caster(self):
        h = run(BASE + [
            C("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva. (Crítico)"),
            C("10:00:06", "Eskualo lancero: -1.122 PdV (fuego)"),
        ])
        f = h.latest()
        rows = f.rows("dano", allies_only=True)
        self.assertEqual(rows[0][0], "Logolidas")
        self.assertEqual(rows[0][1], 1122)
        entry = rows[0][2]["Flecha Explosiva"]
        self.assertEqual(entry.crits, 1)
        self.assertEqual(entry.elements["fuego"], 1122)

    def test_classes_come_from_breed(self):
        f = run(BASE).fights[-1]
        self.assertEqual(f.class_of("Logolidas"), "Ocra")
        self.assertEqual(f.class_of("Slumtank"), "Feca")

    def test_damage_received_counts_as_tanking(self):
        h = run(BASE + [
            C("10:00:05", "Eskualo lancero lanza el hechizo Lanzada."),
            C("10:00:06", "Slumtank: -300 PdV (tierra)"),
            C("10:00:06", "Slumtank: -120 Armadura (Lanzada)"),
        ])
        tank = dict((a, s) for a, _, s in h.latest().rows("tanqueo", allies_only=True))["Slumtank"]
        self.assertEqual(tank["PdV perdidos"].value, 300)
        self.assertEqual(tank["Armadura absorbida"].value, 120)

    def test_friendly_damage_is_not_counted(self):
        h = run(BASE + [
            C("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."),
            C("10:00:06", "Slumtank: -50 PdV (fuego)"),
        ])
        self.assertEqual(h.latest().rows("dano", allies_only=True), [])

    def test_state_applier_gets_later_damage(self):
        h = run(BASE + [
            C("10:00:05", "Logolidas lanza el hechizo Tiro Preciso."),
            C("10:00:05", "Eskualo lancero: Tiro Preciso (Niv. 1)"),
            C("10:00:09", "12 segundos devueltos para el siguiente turno."),
            C("10:00:10", "Slumtank lanza el hechizo Bastión."),
            C("10:00:11", "Eskualo lancero: -200 PdV (fuego) (Tiro Preciso)"),
        ])
        rows = dict((a, v) for a, v, _ in h.latest().rows("dano", allies_only=True))
        self.assertEqual(rows.get("Logolidas"), 200)
        self.assertNotIn("Slumtank", rows)

    def test_turns_are_counted_per_character(self):
        h = run(BASE + [
            C("10:00:05", "Logolidas lanza el hechizo Voltereta."),
            C("10:00:06", "Logolidas lanza el hechizo Flecha Luminosa."),
            C("10:00:08", "Eskualo lancero lanza el hechizo Lanzada."),
            C("10:00:10", "Logolidas lanza el hechizo Tiro Preciso."),
        ])
        self.assertEqual(h.fights[-1].turns["Logolidas"], 2)

    def test_end_of_fight_closes_it(self):
        h = run(BASE + [
            C("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."),
            C("10:00:06", "Eskualo lancero: -10 PdV (fuego)"),
            L("10:01:00", "[FIGHT] End fight with id 77"),
        ])
        self.assertTrue(h.latest().ended)

    def test_two_clients_in_same_file_are_deduplicated(self):
        dup = []
        for line in BASE:
            dup += [line, line]  # cada cliente escribe su copia
        body = [
            C("10:00:05", "Logolidas lanza el hechizo Flecha Explosiva."),
            C("10:00:06", "Eskualo lancero: -500 PdV (fuego)"),
        ]
        for line in body:
            dup += [line, line]
        rows = run(dup).latest().rows("dano", allies_only=True)
        self.assertEqual(rows[0][1], 500)


if __name__ == "__main__":
    unittest.main()
