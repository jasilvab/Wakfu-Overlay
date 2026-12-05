"""Pruebas del detector de pasadas con logs sintéticos que imitan el formato real."""

import datetime as dt
import os
import tempfile
import time
import unittest

from wakfu_overlay.pasadas import detect, hunt_status

L = " INFO {t},100 [AWT-EventQueue-0] (aVM:47) - {m}"
C = "{t},100 - [Información (juego)] {m}"
JOIN = "[_FL_] fightId=77 {n} breed : {b} [{i}] isControlledByAI={ai} obstacleId : {o} join the fight at {{Point3 : (0, 0, 0)}}"


class DetectTests(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        log = [
            L.format(t="23:58:00", m="CREATION DU COMBAT"),
            L.format(t="23:58:01", m=JOIN.format(n="Logolidas", b=9, i=1, ai="false", o=-1)),
            L.format(t="23:58:01", m=JOIN.format(n="Silvass", b=7, i=2, ai="false", o=-1)),
            L.format(t="23:58:01", m=JOIN.format(n="Eskualo Real", b=3001, i=-5, ai="true", o=-1)),
            L.format(t="23:58:02", m=JOIN.format(n="Baliza de alineamiento", b=1, i=-6, ai="true", o=11)),
            L.format(t="00:02:30", m="[FIGHT] End fight with id 77"),
        ]
        chat = [
            C.format(t="23:50:00", m="La misión Caza de los jefes, 51 a 65 ha comenzado."),
            C.format(t="23:50:00", m="La misión Caza del jefe: Eskualo Real ha comenzado."),
            C.format(t="23:50:01", m="La misión Caza de los jefes, 51 a 65 ha comenzado."),
            C.format(t="23:50:01", m="La misión Caza del jefe: Eskualo Real ha comenzado."),
            C.format(t="00:02:31", m="Has recogido 4x Ficha frágil ."),
            C.format(t="00:02:31", m="Has recogido 2x Lágrima de Ogrest ."),
            C.format(t="00:02:31", m="Has recogido 3x Pelopluma de las nieves ."),
            C.format(t="00:02:32", m="Has recogido 10x Ficha frágil ."),
            C.format(t="00:02:33", m="Silvass ha ganado un nivel, (total: 112)"),
            C.format(t="00:10:00", m="Has perdido 22x Lágrima de Ogrest ."),
            C.format(t="00:10:01", m="Has perdido 20x Lágrima de Ogrest ."),
            C.format(t="00:10:02", m="Has completado con éxito la misión Recolección de lágrimas."),
            C.format(t="00:10:02", m="Has completado con éxito la misión Recolección de lágrimas."),
        ]
        for name, lines in (("wakfu.log", log), ("wakfu_chat.log", chat)):
            path = os.path.join(self.dir, name)
            with open(path, "w", encoding="utf-8") as fh:
                fh.write("\n".join(lines) + "\n")
            mtime = time.mktime(dt.datetime(2026, 11, 11, 0, 30).timetuple())
            os.utime(path, (mtime, mtime))
        self.d = detect(self.dir)

    def test_fight_crosses_midnight(self):
        (f,) = self.d["fights"]
        self.assertEqual((f["date"], f["start"], f["end"]), ("2026-11-10", "23:58", "00:02"))
        self.assertEqual([a["name"] for a in f["allies"]], ["Logolidas", "Silvass"])
        self.assertEqual(f["monsters"], ["Eskualo Real"])  # el obstáculo (baliza) no cuenta como monstruo

    def test_loot_goes_to_the_fight(self):
        (f,) = self.d["fights"]
        self.assertEqual(f["loot"], {"Ficha frágil": 14, "Lágrima de Ogrest": 2})

    def test_hunt_detected(self):
        (f,) = self.d["fights"]
        self.assertEqual(f["hunt"], {"min": 51, "max": 65, "boss": "Eskualo Real", "inFight": True})
        hunts = [q for q in self.d["quests"] if q["name"].startswith("Caza de los jefes")]
        self.assertEqual(hunts[0]["count"], 2)  # dos personajes, mensajes intercalados

    def test_tears_quest_and_delivery(self):
        done = [q for q in self.d["quests"] if q["event"] == "done"]
        self.assertEqual((done[0]["name"], done[0]["count"], done[0]["date"]), ("Recolección de lágrimas", 2, "2026-11-11"))
        (dl,) = self.d["delivered"]
        self.assertEqual((dl["qty"], dl["each"], dl["count"]), (42, [22, 20], 2))
        self.assertEqual(self.d["levels"], [{"date": "2026-11-11", "time": "00:02", "name": "Silvass", "level": 112}])

    def test_hunt_status(self):
        st = hunt_status(self.dir, now=dt.datetime(2026, 11, 11, 0, 30))
        self.assertEqual(st, {"min": 51, "max": 65, "boss": "Eskualo Real", "tokens": 14})
        self.assertIsNone(hunt_status(self.dir, now=dt.datetime(2026, 11, 12, 0, 30)))


if __name__ == "__main__":
    unittest.main()
