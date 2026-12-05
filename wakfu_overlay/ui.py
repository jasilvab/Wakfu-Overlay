"""Overlay modular (PyQt6): cada módulo es una ventanita suelta que se coloca donde quieras.

No escribe nada en el juego. Lo único que guarda es dónde dejas cada módulo, su tamaño y si
está visible, en su propio archivo (ver layout_path), nunca en la carpeta del juego.

Módulos: Medidor (daño, curas, armadura, tanqueo), Combate, Daño de monstruos, Enemigos y
Caza Modulox. "Editar diseño" (icono de la bandeja o clic derecho en cualquier módulo)
permite arrastrarlos, cambiarles el tamaño con la rueda y ocultarlos.
"""

from __future__ import annotations

import json
import os
import sys

from PyQt6.QtCore import QPoint, QPointF, QRect, QRectF, QSize, Qt, QTimer
from PyQt6.QtGui import (QAction, QActionGroup, QBrush, QColor, QFont, QFontDatabase, QFontMetricsF, QIcon,
                         QImage, QPainter, QPainterPath, QPen, QPixmap)
from PyQt6.QtWidgets import QApplication, QHBoxLayout, QMenu, QPushButton, QSystemTrayIcon, QWidget

from .data import CLASS_COLORS
from .images import ROOT, Images
from .model import TABS, Fight, History
from .pasadas import hunt_status

INK = QColor("#1a1030")
WHITE = QColor("#ffffff")
SOFT = QColor("#efeaff")
MUTED = QColor("#c9c1e8")
PANEL = QColor(18, 13, 38, 215)
TILE = QColor("#17213a")
TEAL = QColor("#7ef0e2")
ACCENT = QColor("#6B3FD1")
MEDALS = {1: QColor("#f3c64a"), 2: QColor("#cfd6e2"), 3: QColor("#d98f52")}
FALLBACK = ["#4F8EF7", "#F2994A", "#27AE60", "#EB5757", "#9B51E0", "#2DB7C4"]
TAB_WORD = {"dano": "daño", "curas": "curas", "armadura": "armadura", "tanqueo": "daño recibido"}
EDIT_PAD, EDIT_TOP = 8, 30  # margen extra de la ventana mientras se edita (para el borde y la etiqueta)

MODULES = [("combate", "Combate"), ("monstruos", "Daño de monstruos"), ("medidor", "Medidor"),
           ("caza", "Caza Modulox"), ("enemigos", "Enemigos")]


def fmt_num(n: int) -> str:
    return f"{n:,}".replace(",", ".")


def fmt_dur(sec: int) -> str:
    return f"{sec // 60}:{sec % 60:02d}"


def layout_path() -> str:
    base = os.environ.get("APPDATA") if sys.platform.startswith("win") else None
    base = base or os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    return os.path.join(base, "wakfu-overlay", "disposicion.json")


# ── tipografía y dibujo ─────────────────────────────────────────────────────────
class Fonts:
    families: dict[int, str] = {}

    @classmethod
    def load(cls):
        for w in (500, 600, 700):
            path = os.path.join(ROOT, "assets", "fonts", f"Fredoka-{w}.ttf")
            fid = QFontDatabase.addApplicationFont(path) if os.path.isfile(path) else -1
            fams = QFontDatabase.applicationFontFamilies(fid) if fid >= 0 else []
            if fams:
                cls.families[w] = fams[0]

    @classmethod
    def get(cls, px: float, weight: int = 600) -> QFont:
        f = QFont(cls.families.get(weight) or cls.families.get(600) or "Noto Sans")
        f.setPixelSize(max(1, round(px)))
        f.setWeight({500: QFont.Weight.Medium, 600: QFont.Weight.DemiBold, 700: QFont.Weight.Bold}[weight])
        f.setHintingPreference(QFont.HintingPreference.PreferNoHinting)
        return f


def text_w(font: QFont, text: str) -> float:
    return QFontMetricsF(font).horizontalAdvance(text)


def outlined(p: QPainter, x: float, cy: float, text: str, font: QFont, color: QColor, width: float = 3.2) -> float:
    """Texto con contorno oscuro, centrado en vertical en cy, para leerse sobre el juego sin fondo."""
    fm = QFontMetricsF(font)
    path = QPainterPath()
    path.addText(QPointF(x, cy + (fm.ascent() - fm.descent()) / 2), font, text)
    p.strokePath(path.translated(0, 1.6), QPen(QColor(0, 0, 0, 110), width + 1.4, Qt.PenStyle.SolidLine,
                                                Qt.PenCapStyle.RoundCap, Qt.PenJoinStyle.RoundJoin))
    p.strokePath(path, QPen(INK, width, Qt.PenStyle.SolidLine, Qt.PenCapStyle.RoundCap, Qt.PenJoinStyle.RoundJoin))
    p.fillPath(path, color)
    return fm.horizontalAdvance(text)


def plain(p: QPainter, rect: QRectF, text: str, font: QFont, color: QColor, align=Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignLeft):
    p.setFont(font)
    p.setPen(color)
    p.drawText(rect, int(align), text)


def rounded(p: QPainter, rect: QRectF, r: float, fill: QColor, border: QColor | None = None, bw: float = 1.5):
    path = QPainterPath()
    path.addRoundedRect(rect, r, r)
    p.fillPath(path, fill)
    if border is not None:
        p.strokePath(path, QPen(border, bw))


class Pix:
    """Imágenes ya recortadas y escaladas, guardadas en memoria."""

    def __init__(self, images: Images):
        self.images = images
        self.cache: dict[tuple, QPixmap | None] = {}

    def _dpr(self) -> float:
        app = QApplication.instance()
        return app.devicePixelRatio() if app else 1.0

    def circle(self, path: str | None, size: int, focus_y: float = 0.3) -> QPixmap | None:
        key = ("c", path, size)
        if key in self.cache:
            return self.cache[key]
        pm = None
        img = QImage(path) if path else QImage()
        if not img.isNull():
            d = self._dpr()
            px = round(size * d)
            pm = QPixmap(px, px)
            pm.fill(Qt.GlobalColor.transparent)
            q = QPainter(pm)
            q.setRenderHint(QPainter.RenderHint.Antialiasing)
            q.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
            clip = QPainterPath()
            clip.addEllipse(QRectF(0, 0, px, px))
            q.setClipPath(clip)
            s = img.scaled(px, px, Qt.AspectRatioMode.KeepAspectRatioByExpanding, Qt.TransformationMode.SmoothTransformation)
            q.drawImage(QPointF((px - s.width()) / 2, -(s.height() - px) * focus_y), s)
            q.end()
            pm.setDevicePixelRatio(d)
        self.cache[key] = pm
        return pm

    def trimmed(self, path: str | None, size: int) -> QPixmap | None:
        """Monstruo sin el margen transparente, cabido en un cuadrado de size."""
        key = ("t", path, size)
        if key in self.cache:
            return self.cache[key]
        pm = None
        img = QImage(path) if path else QImage()
        if not img.isNull():
            img = img.convertToFormat(QImage.Format.Format_ARGB32)
            w, h = img.width(), img.height()
            xs, ys = [], []
            for y in range(0, h, 2):
                for x in range(0, w, 2):
                    if (img.pixel(x, y) >> 24) > 24:
                        xs.append(x)
                        ys.append(y)
            if xs:
                img = img.copy(QRect(min(xs), min(ys), max(xs) - min(xs) + 2, max(ys) - min(ys) + 2))
            d = self._dpr()
            s = img.scaled(round(size * d), round(size * d), Qt.AspectRatioMode.KeepAspectRatio,
                           Qt.TransformationMode.SmoothTransformation)
            pm = QPixmap.fromImage(s)
            pm.setDevicePixelRatio(d)
        self.cache[key] = pm
        return pm


def class_color(fight: Fight | None, actor: str) -> QColor:
    cls = fight.class_of(actor) if fight else None
    if cls and cls in CLASS_COLORS:
        return QColor(CLASS_COLORS[cls])
    return QColor(FALLBACK[sum(map(ord, actor)) % len(FALLBACK)])


def initials(name: str) -> str:
    w = [x for x in name.replace("-", " ").split() if x]
    return (w[0][0] + w[1][0]).upper() if len(w) > 1 else name[:2]


# ── un módulo = una ventana suelta ──────────────────────────────────────────────
class Module(QWidget):
    key, title = "", ""
    anchor_right = False

    def __init__(self, ctl: "Controller"):
        super().__init__(None, Qt.WindowType.FramelessWindowHint | Qt.WindowType.WindowStaysOnTopHint
                         | Qt.WindowType.Tool)
        self.ctl = ctl
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.setAttribute(Qt.WidgetAttribute.WA_ShowWithoutActivating)
        self.setWindowTitle(f"Wakfu · {self.title}")
        self.hits: list[tuple[QRectF, callable]] = []
        self.content = QSize(10, 10)
        self._drag: QPoint | None = None
        self.origin = QPoint(0, 0)  # esquina del contenido (o borde derecho si anchor_right)

    # medidas
    @property
    def scale(self) -> float:
        return self.ctl.layout["modules"][self.key].get("scale", 1.0)

    def pad(self) -> tuple[int, int]:
        return (EDIT_PAD, EDIT_TOP) if self.ctl.edit else (0, 0)

    def measure(self) -> QSize:
        return QSize(100, 40)

    def relayout(self):
        self.content = self.measure()
        px, pt = self.pad()
        s = self.scale
        w, h = round(self.content.width() * s) + 2 * px, round(self.content.height() * s) + pt + px
        if self.anchor_right:
            x = self.origin.x() - round(self.content.width() * s) - px
        else:
            x = self.origin.x() - px
        geo = QRect(x, self.origin.y() - pt, w, h)
        if geo != self.geometry():
            self.setGeometry(geo)
        self.update()

    def place(self, x: int, y: int):
        self.origin = QPoint(x, y)
        self.relayout()

    # dibujo
    def paintEvent(self, _):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        px, pt = self.pad()
        if self.ctl.edit:
            r = QRectF(self.rect()).adjusted(1, pt - 6, -1, -1)
            rounded(p, r, 8, QColor(14, 10, 30, 70))
            pen = QPen(TEAL if self._drag is None else WHITE, 2, Qt.PenStyle.DashLine)
            path = QPainterPath()
            path.addRoundedRect(r, 8, 8)
            p.strokePath(path, pen)
            f = Fonts.get(12, 600)
            label = f"{self.title}  ·  {int(round(self.scale * 100))}%"
            lw = text_w(f, label) + 18
            rounded(p, QRectF(1, 1, lw, 22), 7, QColor("#14102a"), QColor(126, 240, 226, 150), 1)
            plain(p, QRectF(10, 1, lw, 22), label, f, QColor("#bff7ef"))
        p.translate(px, pt)
        p.scale(self.scale, self.scale)
        self.hits = []
        self.paint(p)

    def paint(self, p: QPainter):
        pass

    def hit(self, rect: QRectF, fn):
        self.hits.append((rect, fn))

    # ratón
    def mousePressEvent(self, e):
        if e.button() != Qt.MouseButton.LeftButton:
            return
        if self.ctl.edit:
            self._drag = e.globalPosition().toPoint() - self.pos()
            self.update()
            return
        px, pt = self.pad()
        pos = (e.position() - QPointF(px, pt)) / self.scale
        for rect, fn in reversed(self.hits):
            if rect.contains(pos):
                fn()
                return

    def mouseMoveEvent(self, e):
        if self._drag is not None and e.buttons() & Qt.MouseButton.LeftButton:
            top_left = e.globalPosition().toPoint() - self._drag
            px, pt = self.pad()
            w = round(self.content.width() * self.scale)
            self.origin = QPoint(top_left.x() + px + (w if self.anchor_right else 0), top_left.y() + pt)
            self.move(top_left)

    def mouseReleaseEvent(self, e):
        if self._drag is not None:
            self._drag = None
            self.ctl.remember(self)
            self.update()

    def wheelEvent(self, e):
        if self.ctl.edit:
            self.ctl.rescale(self, 0.1 if e.angleDelta().y() > 0 else -0.1)

    def contextMenuEvent(self, e):
        self.ctl.menu(self).exec(e.globalPos())


# ── módulos ─────────────────────────────────────────────────────────────────────
def tag(p: QPainter, x: float, y: float, text: str, grip: bool) -> float:
    f = Fonts.get(13, 600)
    w = text_w(f, text) + 20 + (12 if grip else 0)
    r = QRectF(x, y, w, 24)
    rounded(p, r.translated(0, 2), 7, QColor(20, 10, 40, 140))
    rounded(p, r, 7, ACCENT, QColor(255, 255, 255, 90))
    tx = x + 10
    if grip:
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(WHITE)
        for gx in (0, 4):
            for gy in (0, 4, 8):
                p.drawEllipse(QPointF(tx + 1 + gx, y + 8 + gy), 1.2, 1.2)
        tx += 12
    plain(p, QRectF(tx, y, w, 24), text, f, WHITE)
    return w


def arrow(p: QPainter, rect: QRectF, left: bool):
    rounded(p, rect, 7, QColor(20, 14, 42, 190))
    plain(p, rect.translated(0, -1), "‹" if left else "›", Fonts.get(17, 700), WHITE, Qt.AlignmentFlag.AlignCenter)


class Meter(Module):
    key, title = "medidor", "Medidor"
    W, ROW, DROW = 300, 46, 19

    def rows(self):
        f = self.ctl.fight()
        return (f, f.rows(self.ctl.tab, self.ctl.allies_only)) if f else (None, [])

    def measure(self):
        f, rows = self.rows()
        h = 32 + max(1, len(rows)) * self.ROW
        exp = self.ctl.expanded
        for actor, _, sources in rows:
            if actor == exp:
                h += 26 + self.DROW * min(len(sources), 5) + (self.DROW if f and f.turns.get(actor) else 0)
        return QSize(self.W, h)

    def paint(self, p):
        ctl = self.ctl
        key, label = next(t for t in TABS if t[0] == ctl.tab)
        x = tag(p, 0, 0, label, ctl.edit) + 6
        a = QRectF(x, 0, 24, 24)
        arrow(p, a, True)
        self.hit(a, lambda: ctl.step_tab(-1))
        x += 30
        for i, (k, lab) in enumerate(TABS):
            c = QRectF(x + i * 13, 7.5, 9, 9)
            p.setPen(QPen(QColor(255, 255, 255, 200), 1.5))
            p.setBrush(WHITE if k == key else QColor(20, 14, 42, 160))
            p.drawEllipse(c)
            self.hit(c.adjusted(-2, -6, 2, 6), lambda k=k: ctl.set_tab(k))
        x += 4 * 13 + 4
        b = QRectF(x, 0, 24, 24)
        arrow(p, b, False)
        self.hit(b, lambda: ctl.step_tab(1))

        f, rows = self.rows()
        y = 32.0
        if not rows:
            msg = "Esperando combate…" if f is None else f"Nadie tiene {TAB_WORD[key]} en este combate"
            outlined(p, 2, y + 14, msg, Fonts.get(13, 500), SOFT, 2.6)
            return
        total = sum(r[1] for r in rows) or 1
        fv, fn, fm = Fonts.get(19, 700), Fonts.get(12, 500), Fonts.get(11, 700)
        for i, (actor, val, sources) in enumerate(rows):
            cy = y + self.ROW / 2 - 2
            col = class_color(f, actor)
            emb = QRectF(0, cy - 20, 40, 40)
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(INK)
            p.drawEllipse(emb.adjusted(-2, -2, 2, 2))
            breed = f.breed.get(actor)
            pm = ctl.pix.circle(ctl.images.class_icon(breed), 40) if breed is not None else \
                ctl.pix.circle(ctl.images.monster(actor), 40, 0.5)
            if pm:
                p.drawPixmap(emb.topLeft(), pm)
            else:
                p.setBrush(col)
                p.drawEllipse(emb)
                plain(p, emb, initials(actor), Fonts.get(15, 700), WHITE, Qt.AlignmentFlag.AlignCenter)
            p.setPen(QPen(QColor(255, 255, 255, 90), 2))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawEllipse(emb.adjusted(1, 1, -1, -1))
            x = 48.0
            if i < 3:
                m = QRectF(x, cy - 10, 20, 20)
                p.setPen(QPen(INK, 1.5))
                p.setBrush(MEDALS[i + 1])
                p.drawEllipse(m)
                plain(p, m, str(i + 1), fm, QColor("#2a1a00"), Qt.AlignmentFlag.AlignCenter)
            else:
                outlined(p, x + 2, cy, f"{i + 1}°", Fonts.get(14, 600), SOFT, 2.6)
            x += 28
            x += outlined(p, x, cy, fmt_num(val), fv, col.lighter(160) if col.lightness() < 150 else col.lighter(125)) + 8
            if ctl.show_names:
                name = QFontMetricsF(fn).elidedText(f"{actor} · {round(100 * val / total)}%", Qt.TextElideMode.ElideRight, self.W - x - 4)
                outlined(p, x, cy + 1, name, fn, SOFT, 2.4)
            self.hit(QRectF(0, y, self.W, self.ROW), lambda a=actor: ctl.toggle_expand(a))
            y += self.ROW
            if actor == ctl.expanded:
                y = self.detail(p, f, actor, val, sources, y)

    def detail(self, p, f, actor, val, sources, y):
        turns = f.turns.get(actor, 0) if f else 0
        items = sorted(sources.items(), key=lambda kv: kv[1].value, reverse=True)[:5]
        h = 16 + self.DROW * len(items) + (self.DROW if turns else 0)
        box = QRectF(48, y - 4, self.W - 50, h)
        rounded(p, box, 9, PANEL, QColor(255, 255, 255, 36), 1)
        fs, fp = Fonts.get(12.5, 500), Fonts.get(11, 500)
        yy = box.top() + 8
        if turns:
            plain(p, QRectF(box.left() + 10, yy, box.width() - 20, self.DROW),
                  f"{fmt_num(val // turns)} por turno · {turns} turno{'s' if turns != 1 else ''}", fp, TEAL)
            yy += self.DROW
        for label, e in items:
            r = QRectF(box.left() + 10, yy, box.width() - 20, self.DROW)
            pct = f"{round(100 * e.value / (val or 1))}%"
            num = fmt_num(e.value)
            right = text_w(fs, num) + 40
            plain(p, r.adjusted(0, 0, -right, 0), QFontMetricsF(fs).elidedText(label, Qt.TextElideMode.ElideRight, r.width() - right), fs, WHITE)
            plain(p, r.adjusted(0, 0, -36, 0), num, fs, WHITE, Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignRight)
            plain(p, r, pct, fp, MUTED, Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignRight)
            yy += self.DROW
        return y + h + 4


class FightPill(Module):
    key, title = "combate", "Combate"

    def texts(self):
        ctl = self.ctl
        f, fights = ctl.fight(), ctl.history.visible()
        if f is None:
            return "Esperando combate", ctl.reading_label(), False
        n = fights.index(f) + 1 if f in fights else len(fights)
        live = not f.ended
        return (f"Combate {n}/{len(fights)}",
                f"{fmt_dur(f.elapsed)} · {'en curso' if live else 'terminado'}" + ("" if ctl.follow else " · fijado"), live)

    def measure(self):
        a, b, _ = self.texts()
        return QSize(round(12 + 14 + text_w(Fonts.get(14, 600), a) + 8 + text_w(Fonts.get(13, 500), b) + 8 + 56 + 8), 38)

    def paint(self, p):
        a, b, live = self.texts()
        w = self.content.width()
        rounded(p, QRectF(1, 1, w - 2, 34), 10, PANEL, QColor(255, 255, 255, 40))
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(QColor("#3DDC84") if live else QColor("#9a93b5"))
        p.drawEllipse(QPointF(16, 18), 4, 4)
        x = 26 + outlined(p, 26, 18, a, Fonts.get(14, 600), WHITE, 2.4) + 8
        plain(p, QRectF(x, 1, 400, 34), b, Fonts.get(13, 500), MUTED)
        r1, r2 = QRectF(w - 62, 6, 24, 24), QRectF(w - 34, 6, 24, 24)
        arrow(p, r1, True)
        arrow(p, r2, False)
        self.hit(r1, lambda: self.ctl.step_fight(-1))
        self.hit(r2, lambda: self.ctl.step_fight(1))


class MonsterDamage(Module):
    key, title = "monstruos", "Daño de monstruos"

    def hitters(self):
        f = self.ctl.fight()
        if not f:
            return []
        return sorted(((m, f.dealt(m)) for m in f.monsters() if f.dealt(m) > 0), key=lambda x: -x[1])[:5]

    def measure(self):
        n = len(self.hitters())
        return QSize(max(190, 40 + n * 62), 32 + 62)

    def paint(self, p):
        tag(p, 0, 0, "Daño de monstruos", self.ctl.edit)
        hs = self.hitters()
        outlined(p, 2, 54, str(len(hs)), Fonts.get(26, 700), QColor("#d9ccff"))
        x = 34.0
        if not hs:
            outlined(p, x, 54, "Nadie te ha pegado todavía", Fonts.get(12, 500), SOFT, 2.4)
        for name, dealt in hs:
            r = QRectF(x + 10, 32, 38, 38)
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(QColor("#2b223f"))
            p.drawEllipse(r)
            pm = self.ctl.pix.trimmed(self.ctl.images.monster(name), 32)
            if pm:
                p.drawPixmap(QPointF(r.center().x() - pm.width() / pm.devicePixelRatio() / 2,
                                     r.center().y() - pm.height() / pm.devicePixelRatio() / 2), pm)
            else:
                plain(p, r, initials(name), Fonts.get(14, 700), WHITE, Qt.AlignmentFlag.AlignCenter)
            p.setPen(QPen(INK, 2))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawEllipse(r)
            txt = fmt_num(dealt)
            fw = text_w(Fonts.get(12, 600), txt)
            outlined(p, r.center().x() - fw / 2, 80, txt, Fonts.get(12, 600), WHITE, 2.4)
            x += 62


class Enemies(Module):
    key, title = "enemigos", "Enemigos"
    anchor_right = True
    T = 62

    def foes(self):
        f = self.ctl.fight()
        return (f, f.monsters()[:6]) if f else (None, [])

    def selected(self, f, foes):
        if not foes:
            return None
        if self.ctl.foe in foes:
            return self.ctl.foe
        bosses = [m for m in foes if self.ctl.images.is_boss(m)]
        return bosses[0] if bosses else foes[0]

    def card_w(self, name):
        f = self.ctl.fight()
        sub = f"Recibió {fmt_num(f.received(name))} · hizo {fmt_num(f.dealt(name))}" if f else ""
        return max(170, text_w(Fonts.get(19, 700), name) + 90, text_w(Fonts.get(12, 500), sub) + 90)

    def measure(self):
        f, foes = self.foes()
        sel = self.selected(f, foes)
        if not foes:
            return QSize(200, self.T)
        return QSize(round(len(foes) * (self.T + 8) + self.card_w(sel)), self.T + 4)

    def paint(self, p):
        f, foes = self.foes()
        if not foes:
            outlined(p, 4, self.T / 2, "Sin enemigos todavía", Fonts.get(13, 500), SOFT, 2.4)
            return
        sel = self.selected(f, foes)
        top = max(f.received(m) for m in foes) or 1
        total = sum(f.received(m) for m in foes) or 1
        x = 0.0
        for m in foes:
            r = QRectF(x + 1, 1, self.T, self.T)
            on = m == sel
            rounded(p, r, 12, TILE, TEAL if on else QColor(255, 255, 255, 46), 2)
            pm = self.ctl.pix.trimmed(self.ctl.images.monster(m), 50)
            if pm:
                d = pm.devicePixelRatio()
                p.drawPixmap(QPointF(r.center().x() - pm.width() / d / 2, r.top() + 4 + (50 - pm.height() / d) / 2), pm)
            else:
                plain(p, r, initials(m), Fonts.get(20, 700), QColor("#e9f1ff"), Qt.AlignmentFlag.AlignCenter)
            rec = f.received(m)
            plain(p, QRectF(r.left(), r.top() + 2, r.width() - 5, 14), f"{round(100 * rec / total)}%", Fonts.get(10, 600),
                  QColor("#c9d6f2"), Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
            bar = QRectF(r.left() + 2, r.bottom() - 6, (r.width() - 4) * max(0.06, rec / top), 4)
            rounded(p, bar, 2, QColor("#ef7a4f"))
            self.hit(r, lambda m=m: self.ctl.select_foe(m))
            x += self.T + 8
        cw = self.card_w(sel)
        card = QRectF(x + 1, 1, cw - 2, self.T)
        rounded(p, card, 12, QColor("#121a30"), TEAL, 2)
        outlined(p, card.left() + 16, card.top() + 22, sel, Fonts.get(19, 700), WHITE, 2.6)
        plain(p, QRectF(card.left() + 16, card.top() + 34, cw - 80, 20),
              f"Recibió {fmt_num(f.received(sel))} · hizo {fmt_num(f.dealt(sel))}", Fonts.get(12, 500), QColor("#b9c6e4"))
        img = QRectF(card.right() - 54, card.top() + 8, 46, 46)
        rounded(p, img, 10, QColor("#22304f"))
        pm = self.ctl.pix.trimmed(self.ctl.images.monster(sel), 42)
        if pm:
            d = pm.devicePixelRatio()
            p.drawPixmap(QPointF(img.center().x() - pm.width() / d / 2, img.center().y() - pm.height() / d / 2), pm)


class Hunt(Module):
    key, title = "caza", "Caza Modulox"

    def parts(self):
        st = self.ctl.hunt
        if not st:
            return None
        band = f"{st['min']}–{st['max']}" if st.get("min") else "—"
        extra = " · ".join(x for x in (st.get("boss"), f"{st['tokens']} fichas" if st.get("tokens") else None) if x)
        return band, extra

    def measure(self):
        pr = self.parts()
        if not pr:
            return QSize(150, 30)
        return QSize(round(70 + text_w(Fonts.get(22, 700), pr[0]) + 10 + text_w(Fonts.get(13, 500), pr[1]) + 10), 32)

    def paint(self, p):
        pr = self.parts()
        if not pr:
            outlined(p, 2, 15, "Sin caza Modulox hoy", Fonts.get(12, 500), MUTED, 2.4)
            return
        x = 2 + outlined(p, 2, 17, "FRANJA", Fonts.get(12, 700), QColor("#e5dcff"), 2.4) + 8
        x += outlined(p, x, 15, pr[0], Fonts.get(22, 700), WHITE) + 10
        outlined(p, x, 17, pr[1], Fonts.get(13, 500), SOFT, 2.4)


# ── barra de edición ────────────────────────────────────────────────────────────
class EditBar(QWidget):
    def __init__(self, ctl: "Controller"):
        super().__init__(None, Qt.WindowType.FramelessWindowHint | Qt.WindowType.WindowStaysOnTopHint | Qt.WindowType.Tool)
        self.ctl = ctl
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.setStyleSheet(f"""
            QPushButton {{ font-family: '{Fonts.families.get(600, "Noto Sans")}'; font-size: 13px; font-weight: 600;
                           color: #cfc8ea; background: transparent; border: 1px solid rgba(255,255,255,0.18);
                           border-radius: 9px; padding: 6px 10px; }}
            QPushButton:checked {{ background: rgba(126,240,226,0.14); border-color: rgba(126,240,226,0.6); color: #e9fffb; }}
            QPushButton#main {{ background: #7ef0e2; color: #0d1f1d; border: none; }}
            QPushButton#plain {{ background: rgba(255,255,255,0.08); border: none; color: #efeaff; }}
        """)
        lay = QHBoxLayout(self)
        lay.setContentsMargins(14, 10, 10, 10)
        lay.setSpacing(8)
        self.buttons = {}
        for key, title in MODULES:
            b = QPushButton(title)
            b.setCheckable(True)
            b.toggled.connect(lambda on, k=key: ctl.set_visible(k, on))
            lay.addWidget(b)
            self.buttons[key] = b
        reset = QPushButton("Restablecer")
        reset.setObjectName("plain")
        reset.clicked.connect(ctl.reset_layout)
        done = QPushButton("Listo, fijar")
        done.setObjectName("main")
        done.clicked.connect(lambda: ctl.set_edit(False))
        lay.addWidget(reset)
        lay.addWidget(done)

    def sync(self):
        for key, b in self.buttons.items():
            b.blockSignals(True)
            b.setChecked(self.ctl.layout["modules"][key].get("show", True))
            b.blockSignals(False)

    def paintEvent(self, _):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        rounded(p, QRectF(self.rect()).adjusted(0.5, 0.5, -0.5, -0.5), 14, QColor("#14102a"), QColor(255, 255, 255, 36), 1)

    def show_centered(self):
        self.sync()
        self.adjustSize()
        g = QApplication.primaryScreen().availableGeometry()
        self.move(g.center().x() - self.width() // 2, g.bottom() - self.height() - 24)
        self.show()


# ── controlador ─────────────────────────────────────────────────────────────────
class Controller:
    def __init__(self, watcher, history: History, poll_ms: int, opacity: float, allies_only: bool, edit: bool = False):
        self.watcher, self.history = watcher, history
        self.images = Images()
        self.pix = Pix(self.images)
        self.tab, self.allies_only, self.follow, self.pinned = "dano", allies_only, True, None
        self.expanded: str | None = None
        self.foe: str | None = None
        self.hunt = None
        self._hunt_mtime = None
        self.show_names = True
        self.edit = False
        self.layout = self.load_layout()
        self.layout.setdefault("opacity", opacity)
        self.mods: dict[str, Module] = {m.key: m(self) for m in (FightPill, MonsterDamage, Meter, Hunt, Enemies)}
        self.bar = EditBar(self)
        for key, mod in self.mods.items():
            cfg = self.layout["modules"][key]
            mod.place(cfg["x"], cfg["y"])
            mod.setWindowOpacity(self.layout["opacity"])
        self.tray = None
        self.apply_clickthrough()
        self.show_modules()
        self.tray = self.make_tray()
        self.save_timer = QTimer()
        self.save_timer.setSingleShot(True)
        self.save_timer.timeout.connect(self.save_layout)
        self.timer = QTimer()
        self.timer.timeout.connect(self.tick)
        self.timer.start(poll_ms)
        self.hunt_timer = QTimer()
        self.hunt_timer.timeout.connect(self.read_hunt)
        self.hunt_timer.start(5000)
        self.read_hunt()
        self.tick()
        if edit:
            self.set_edit(True)

    # disposición
    def defaults(self) -> dict:
        g = QApplication.primaryScreen().availableGeometry()
        x0, y0, right = g.left() + 24, g.top() + 36, g.right() - 24
        pos = {"combate": (x0, y0), "monstruos": (x0, y0 + 76), "medidor": (x0, y0 + 210),
               "caza": (x0, y0 + 560), "enemigos": (right, y0)}
        return {"modules": {k: {"x": x, "y": y, "scale": 1.0, "show": True} for k, (x, y) in pos.items()},
                "clickthrough": False}

    def load_layout(self) -> dict:
        lay = self.defaults()
        try:
            with open(layout_path(), encoding="utf-8") as fh:
                saved = json.load(fh)
            for k, v in saved.get("modules", {}).items():
                if k in lay["modules"]:
                    lay["modules"][k].update({kk: v[kk] for kk in ("x", "y", "scale", "show") if kk in v})
            for k in ("opacity", "clickthrough"):
                if k in saved:
                    lay[k] = saved[k]
        except (OSError, ValueError):
            pass
        return lay

    def save_layout(self):
        path = layout_path()
        try:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            tmp = path + ".tmp"
            with open(tmp, "w", encoding="utf-8") as fh:
                json.dump(self.layout, fh, indent=1)
            os.replace(tmp, path)
        except OSError:
            pass

    def remember(self, mod: Module):
        cfg = self.layout["modules"][mod.key]
        cfg["x"], cfg["y"] = mod.origin.x(), mod.origin.y()
        self.save_timer.start(400)

    def rescale(self, mod: Module, d: float):
        cfg = self.layout["modules"][mod.key]
        cfg["scale"] = max(0.7, min(1.6, round(cfg.get("scale", 1.0) + d, 1)))
        mod.relayout()
        self.save_timer.start(400)

    def set_visible(self, key: str, on: bool):
        self.layout["modules"][key]["show"] = on
        self.show_modules()
        self.save_timer.start(400)

    def show_modules(self):
        for key, mod in self.mods.items():
            show = self.layout["modules"][key].get("show", True)
            if show and not mod.isVisible():
                mod.show()
            elif not show and mod.isVisible():
                mod.hide()

    def reset_layout(self):
        d = self.defaults()
        for key, mod in self.mods.items():
            self.layout["modules"][key] = d["modules"][key]
            mod.place(d["modules"][key]["x"], d["modules"][key]["y"])
        self.show_modules()
        self.bar.sync()
        self.save_timer.start(400)

    def set_edit(self, on: bool):
        self.edit = on
        self.apply_clickthrough()
        for mod in self.mods.values():
            mod.setCursor(Qt.CursorShape.OpenHandCursor if on else Qt.CursorShape.ArrowCursor)
            mod.relayout()
        if on:
            self.bar.show_centered()
        else:
            self.bar.hide()
            self.save_layout()

    def apply_clickthrough(self):
        through = bool(self.layout.get("clickthrough")) and not self.edit
        for mod in self.mods.values():
            if bool(mod.windowFlags() & Qt.WindowType.WindowTransparentForInput) != through:
                vis = mod.isVisible()
                mod.setWindowFlag(Qt.WindowType.WindowTransparentForInput, through)
                if vis:
                    mod.show()

    def set_opacity(self, v: float):
        self.layout["opacity"] = v
        for mod in self.mods.values():
            mod.setWindowOpacity(v)
        self.save_timer.start(400)

    # menú y bandeja
    def menu(self, parent=None) -> QMenu:
        m = QMenu(parent)
        self.fill_menu(m, parent)
        return m

    def fill_menu(self, m: QMenu, parent=None):
        a = QAction("Editar diseño", m, checkable=True)
        a.setChecked(self.edit)
        a.toggled.connect(self.set_edit)
        m.addAction(a)
        vis = m.addMenu("Módulos")
        for key, title in MODULES:
            act = QAction(title, vis, checkable=True)
            act.setChecked(self.layout["modules"][key].get("show", True))
            act.toggled.connect(lambda on, k=key: self.set_visible(k, on))
            vis.addAction(act)
        if isinstance(parent, Module):
            size = m.addMenu(f"Tamaño de «{parent.title}»")
            for v in (0.8, 0.9, 1.0, 1.15, 1.3, 1.5):
                act = QAction(f"{int(v * 100)}%", size, checkable=True)
                act.setChecked(abs(parent.scale - v) < 0.05)
                act.triggered.connect(lambda _, v=v, mod=parent: self.rescale(mod, v - mod.scale))
                size.addAction(act)
        op = m.addMenu("Opacidad")
        g = QActionGroup(op)
        for v in (1.0, 0.9, 0.75, 0.6):
            act = QAction(f"{int(v * 100)}%", op, checkable=True)
            act.setChecked(abs(self.layout["opacity"] - v) < 0.03)
            act.triggered.connect(lambda _, v=v: self.set_opacity(v))
            g.addAction(act)
            op.addAction(act)
        ally = QAction("Mostrar solo aliados", m, checkable=True)
        ally.setChecked(self.allies_only)
        ally.toggled.connect(self.set_allies)
        m.addAction(ally)
        names = QAction("Nombres en el medidor", m, checkable=True)
        names.setChecked(self.show_names)
        names.toggled.connect(self.set_names)
        m.addAction(names)
        ct = QAction("Dejar pasar los clics al juego", m, checkable=True)
        ct.setChecked(bool(self.layout.get("clickthrough")))
        ct.setEnabled(self.tray is not None)
        ct.setToolTip("Para quitarlo luego usa el icono de la bandeja")
        ct.toggled.connect(self.set_clickthrough)
        m.addAction(ct)
        m.addAction("Ir al combate actual", self.go_latest)
        m.addSeparator()
        m.addAction("Cerrar overlay", self.quit)

    def make_tray(self):
        if not QSystemTrayIcon.isSystemTrayAvailable():
            return None
        icon_path = self.images.class_icon(9)
        tray = QSystemTrayIcon(QIcon(icon_path) if icon_path else QIcon())
        tray.setToolTip("Wakfu Overlay")
        tray.activated.connect(lambda r: self.set_edit(not self.edit) if r == QSystemTrayIcon.ActivationReason.Trigger else None)
        self.tray_menu = QMenu()
        self.tray_menu.aboutToShow.connect(lambda: (self.tray_menu.clear(), self.fill_menu(self.tray_menu)))
        tray.setContextMenu(self.tray_menu)
        tray.show()
        return tray

    def set_clickthrough(self, on: bool):
        self.layout["clickthrough"] = on
        self.apply_clickthrough()
        self.save_timer.start(400)

    def set_allies(self, v):
        self.allies_only = v
        self.refresh()

    def set_names(self, v):
        self.show_names = v
        self.refresh()

    def quit(self):
        self.save_layout()
        QApplication.quit()

    # estado del combate
    def fight(self) -> Fight | None:
        if not self.follow and self.pinned in self.history.fights:
            return self.pinned
        return self.history.latest()

    def go_latest(self):
        self.follow, self.pinned, self.expanded, self.foe = True, None, None, None
        self.refresh()

    def step_fight(self, d: int):
        fights = self.history.visible()
        if not fights:
            return
        cur = self.fight()
        idx = max(0, min(len(fights) - 1, (fights.index(cur) if cur in fights else len(fights) - 1) + d))
        if idx == len(fights) - 1 and d > 0:
            return self.go_latest()
        self.follow, self.pinned, self.expanded, self.foe = False, fights[idx], None, None
        self.refresh()

    def set_tab(self, k):
        self.tab, self.expanded = k, None
        self.refresh()

    def step_tab(self, d):
        keys = [k for k, _ in TABS]
        self.set_tab(keys[(keys.index(self.tab) + d) % len(keys)])

    def toggle_expand(self, actor):
        self.expanded = None if self.expanded == actor else actor
        self.refresh()

    def select_foe(self, name):
        self.foe = name
        self.refresh()

    def reading_label(self) -> str:
        paths = self.watcher.watched()
        return "leyendo " + os.path.basename(paths[-1]) if paths else "no encuentro wakfu.log"

    def read_hunt(self):
        path = os.path.join(self.watcher.dir, "wakfu_chat.log")
        try:
            mt = os.path.getmtime(path)
        except OSError:
            mt = None
        if mt != self._hunt_mtime:
            self._hunt_mtime = mt
            try:
                self.hunt = hunt_status(self.watcher.dir) if mt else None
            except OSError:
                self.hunt = None
            self.mods["caza"].relayout()

    def tick(self):
        try:
            self.watcher.poll()
        except OSError:
            pass
        self.refresh()

    def refresh(self):
        for mod in self.mods.values():
            mod.relayout()


def run_gui(watcher, history, poll_ms, opacity, allies_only, screenshot: str | None = None,
            edit: bool = False, fight_index: int | None = None, tab: str | None = None,
            expand_first: bool = False, background: str | None = None) -> int:
    app = QApplication.instance() or QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    Fonts.load()
    ctl = Controller(watcher, history, poll_ms, opacity, allies_only, edit=edit)
    if screenshot:  # solo para pruebas de desarrollo: compone los módulos sobre una imagen
        def snap():
            fights = history.visible()
            if fight_index is not None and fights:
                ctl.follow, ctl.pinned = False, fights[fight_index]
            if tab:
                ctl.tab = tab
            f = ctl.fight()
            if expand_first and f:
                rows = f.rows(ctl.tab, ctl.allies_only)
                ctl.expanded = rows[0][0] if rows else None
            g = QApplication.primaryScreen().availableGeometry()
            demo = {"combate": (24, 36), "monstruos": (24, 112), "medidor": (24, 246), "caza": (24, 600), "enemigos": (1416, 36)}
            for key, (x, y) in demo.items():
                ctl.mods[key].origin = QPoint(g.left() + x, g.top() + y)
            ctl.refresh()
            app.processEvents()
            canvas = QImage(1440, 810, QImage.Format.Format_ARGB32)
            canvas.fill(QColor("#b08636"))
            p = QPainter(canvas)
            if background and os.path.isfile(background):
                p.drawImage(QRect(0, 0, 1440, 810), QImage(background))
            for mod in ctl.mods.values():
                if mod.isVisible():
                    pos = mod.geometry().topLeft() - g.topLeft()
                    p.drawPixmap(pos, mod.grab())
            if ctl.bar.isVisible():
                p.drawPixmap(QPoint(720 - ctl.bar.width() // 2, 810 - ctl.bar.height() - 24), ctl.bar.grab())
            p.end()
            canvas.save(screenshot)
            app.quit()
        QTimer.singleShot(600, snap)
    return app.exec()
