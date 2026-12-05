"""Pruebas del normalizador de Wakfuli con una respuesta reducida de su API (misma forma que la real)."""

import unittest

from wakfu_overlay.wakfuli import build_uuid, normalize

RAW = {"data": {
    "uuid": "d7d273b2-86d2-44d8-a00b-ba93d48407a4", "name": "kana v2", "characterClass": "enutrof", "level": 245,
    "version": "1.93.1.5367.336", "user": {"username": "alguien"},
    "equipments": [
        {"id": 0, "data": {"id": "HEAD"}, "itemId": 1, "item": {
            "name": "Sombrero burlón", "level": 200, "rarity": "LEGENDARY",
            "encyclopedia_link": "https://www.wakfu.com/es/mmorpg/enciclopedia/armaduras/26323",
            "acquisition_method": ["dominant_monsters", "boss"],
            "acquisition_data": {"monsters": {
                "boss": [{"idMob": 5650, "name": "Protozortiempo"}, {"idMob": 5650, "name": "Protozortiempo"}],
                "dominant_monsters": [{"idMob": 5651, "name": "Máquinas de Nox dominantes"}]}},
            "effects": [
                {"type": "AP", "value": 1, "format": " 1 PA"},
                {"type": "HP", "value": 625, "format": " 625 PdV"},
                {"type": "DMG_IN_PERCENT", "value": 350, "format": "350 Dominio en 2 elementos"},
            ]}},
        {"id": 1, "data": {"id": "NECK"}, "itemId": None, "item": None},
        {"id": 2, "data": {"id": "CHEST"}, "itemId": 2, "item": {
            "name": "Coraza", "level": 200, "rarity": "MYTHIC",
            "acquisition_method": ["boss", "fragments"],
            "acquisition_data": {"fragments": [{"name": "Fragmento de coraza", "quantity": 100}]},
            "effects": [{"type": "HP", "value": 500, "format": " 500 PdV"}]}},
    ],
    "sublimations": [
        {"id": 0, "sublimationData": {"name": "Congelación III", "rarity": "LEGENDARY",
                                      "effects": [{"type": None, "value": 8519, "format": "8519 {[99>3]?:}"}]}},
        {"id": 1, "sublimationData": None},
    ],
}}


class WakfuliTests(unittest.TestCase):
    def test_uuid_from_any_link(self):
        self.assertEqual(build_uuid("https://wakfuli.com/es/builder/D7D273B2-86d2-44d8-a00b-ba93d48407a4/items"),
                         "d7d273b2-86d2-44d8-a00b-ba93d48407a4")
        with self.assertRaises(ValueError):
            build_uuid("https://wakfuli.com/builder/public")

    def test_normalize(self):
        b = normalize(RAW)
        self.assertEqual(b["cls"], "Anutrof")
        self.assertEqual(b["level"], 245)
        self.assertEqual([i["slotName"] for i in b["items"]], ["Casco", "Coraza"])
        self.assertEqual(b["sublimations"], [{"name": "Congelación III", "rarity": "LEGENDARY", "have": False,
                                               "src": {"how": [], "mobs": {}, "frag": []}}])
        self.assertEqual(b["items"][0]["src"], {"how": ["dominant_monsters", "boss"], "frag": [], "mobs": {
            "boss": ["Protozortiempo"], "dominant_monsters": ["Máquinas de Nox dominantes"]}})
        self.assertEqual(b["items"][1]["src"]["frag"], [{"name": "Fragmento de coraza", "qty": 100}])
        totals = {t["label"]: t["value"] for t in b["totals"]}
        self.assertEqual(totals["PdV"], 1125)
        self.assertEqual(totals["Dominio en 2 elementos"], 350)
        self.assertEqual(b["url"], "https://wakfuli.com/builder/d7d273b2-86d2-44d8-a00b-ba93d48407a4")


if __name__ == "__main__":
    unittest.main()
