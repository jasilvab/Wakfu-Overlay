"""Importa UNA build pública de Wakfuli (wakfuli.com) a partir de su enlace.

Usa la misma API que la propia página de Wakfuli usa para mostrar una build
(`api.wakfuli.com/api/v2/builds/<id>`), con una sola petición por build y solo
cuando tú lo pides. No recorre listados ni descarga el sitio: los términos de
Wakfuli prohíben "hacer scraping de sus datos a gran escala por medios
automáticos", así que este módulo se limita a lo que harías abriendo la build
en el navegador.
"""

from __future__ import annotations

import json
import re
import urllib.request

API = "https://api.wakfuli.com/api/v2/builds/{uuid}"
USER_AGENT = "WakfuOverlay/0.1 (importador personal: una build a peticion del usuario)"
RE_UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", re.IGNORECASE)

# clase en Wakfuli -> nombre en el cliente en español
CLASS_ES = {
    "feca": "Feca", "osamodas": "Osamodas", "enutrof": "Anutrof", "sram": "Sram", "xelor": "Xelor",
    "ecaflip": "Zurcarák", "eniripsa": "Aniripsa", "iop": "Yopuka", "cra": "Ocra", "sadida": "Sadida",
    "sacrier": "Sacrógrito", "sacrieur": "Sacrógrito", "pandawa": "Pandawa", "rogue": "Tymador",
    "roublard": "Tymador", "zobal": "Zobal", "masqueraider": "Zobal", "ouginak": "Uginak",
    "steamer": "Steamer", "foggernaut": "Steamer", "eliotrope": "Selatrop", "huppermage": "Hipermago",
}
SLOT_ES = {
    "HEAD": "Casco", "NECK": "Amuleto", "CHEST": "Coraza", "LEFT_HAND": "Anillo izq.", "RIGHT_HAND": "Anillo der.",
    "LEGS": "Botas", "BACK": "Capa", "SHOULDERS": "Hombreras", "BELT": "Cinturón", "FIRST_WEAPON": "Arma",
    "SECOND_WEAPON": "Segunda mano", "ACCESSORY": "Emblema", "PET": "Mascota", "COSTUME": "Traje",
    "MOUNT": "Montura", "AURA": "Aura", "RUN": "Carrera",
}
RE_LEADING_NUM = re.compile(r"^\s*-?\d[\d.,]*\s*%?\s*")


def build_uuid(link: str) -> str:
    m = RE_UUID.search(link or "")
    if not m:
        raise ValueError("No encuentro el identificador de la build en ese enlace. "
                         "Debe parecerse a https://wakfuli.com/builder/0dd86739-207f-40c7-b701-4c2e4e9d94fa")
    return m.group(0).lower()


def fetch_build(link: str, lang: str = "es", timeout: float = 15.0) -> dict:
    """Una sola petición GET a la API pública de Wakfuli. Devuelve el JSON tal cual."""
    uuid = build_uuid(link)
    req = urllib.request.Request(API.format(uuid=uuid), headers={
        "User-Agent": USER_AGENT, "Accept": "application/json", "Accept-Language": lang,
    })
    with urllib.request.urlopen(req, timeout=timeout) as resp:  # noqa: S310 (URL fija de Wakfuli)
        return json.loads(resp.read().decode("utf-8"))


def _label(effect: dict) -> str:
    return RE_LEADING_NUM.sub("", (effect.get("format") or "").strip()).strip() or (effect.get("type") or "?")


def sources(it: dict) -> dict:
    """Cómo se consigue un objeto, según Wakfuli.

    `how` son los métodos tal cual (boss, dominant_monsters, monsters, ultimate_boss, crafting,
    fragments, other…); `mobs` agrupa los nombres de monstruo por método; `frag` lista los
    fragmentos y cuántos hacen falta.
    """
    acq = it.get("acquisition_data") or {}
    mobs = {}
    for kind, lst in (acq.get("monsters") or {}).items():
        names = [m.get("name") for m in lst or [] if m.get("name")]
        if names:
            mobs[kind] = list(dict.fromkeys(names))
    frag = [{"name": f.get("name") or "?", "qty": f.get("quantity")} for f in acq.get("fragments") or []]
    return {"how": list(it.get("acquisition_method") or []), "mobs": mobs, "frag": frag}


def normalize(raw: dict, link: str | None = None) -> dict:
    """Convierte la respuesta de Wakfuli al formato de build de la app."""
    d = raw.get("data", raw)
    items, totals = [], {}
    for eq in d.get("equipments") or []:
        it = eq.get("item")
        if not it:
            continue
        slot = (eq.get("data") or {}).get("id") or ""
        effects = []
        for e in it.get("effects") or []:
            text = (e.get("format") or "").strip()
            if not text or "{" in text:
                continue
            effects.append(text)
            if isinstance(e.get("value"), (int, float)):
                lab = _label(e)
                totals[lab] = totals.get(lab, 0) + e["value"]
        items.append({
            "slot": slot, "slotName": SLOT_ES.get(slot, slot.title()), "name": it.get("name") or "?",
            "level": it.get("level"), "rarity": it.get("rarity") or "", "link": it.get("encyclopedia_link") or "",
            "effects": effects, "have": False, "src": sources(it),
        })
    sublis = []
    for s in d.get("sublimations") or []:
        sd = s.get("sublimationData")
        if sd:
            sublis.append({"name": sd.get("name") or "?", "rarity": sd.get("rarity") or "", "have": False,
                           "src": sources(sd)})
    uuid = d.get("uuid") or (build_uuid(link) if link else "")
    return {
        "source": "wakfuli",
        "url": link or (f"https://wakfuli.com/builder/{uuid}" if uuid else ""),
        "uuid": uuid,
        "name": d.get("name") or "Build de Wakfuli",
        "cls": CLASS_ES.get((d.get("characterClass") or "").lower(), (d.get("characterClass") or "").title()),
        "level": d.get("level"),
        "version": d.get("version") or "",
        "author": ((d.get("user") or {}).get("username")) or "",
        "items": items,
        "sublimations": sublis,
        "totals": [{"label": k, "value": v} for k, v in sorted(totals.items(), key=lambda kv: -abs(kv[1]))],
    }
