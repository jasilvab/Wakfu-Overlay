'use strict';
// Overlay modular: dibuja los módulos con la vista que da el núcleo en Rust.
// Todo lo que se guarda es la disposición, en la carpeta propia del overlay.

const TAURI = window.__TAURI__;
const invoke = (cmd, args) => (TAURI ? TAURI.core.invoke(cmd, args) : Promise.reject(new Error('sin Tauri')));
const IS_WIN = navigator.userAgent.includes('Windows');
const ASSET = window.__ASSET_BASE__ || (IS_WIN ? 'http://wo.localhost/' : 'wo://localhost/');
const asset = (rel, trim) => (rel ? ASSET + encodeURI(rel) + (trim ? '?trim' : '') : null);

document.head.insertAdjacentHTML('beforeend', '<style>' + [500, 600, 700].map((w) =>
  `@font-face{font-family:Fredoka;font-weight:${w};src:url(${ASSET}fonts/Fredoka-${w}.ttf) format("truetype")}`).join('') + '</style>');

const MODS = [['combate', 'Combate'], ['monstruos', 'Daño de monstruos'], ['medidor', 'Medidor'], ['caza', 'Caza Modulox'], ['enemigos', 'Enemigos']];
const TABS = [['dano', 'Daño', 'daño'], ['curas', 'Curas', 'curas'], ['armadura', 'Armadura', 'armadura'], ['tanqueo', 'Tanqueo', 'daño recibido']];
const FALLBACK = ['#4F8EF7', '#F2994A', '#27AE60', '#EB5757', '#9B51E0', '#2DB7C4'];
const GRIP = '<span class="grip"><svg width="8" height="12" viewBox="0 0 8 12" fill="currentColor" aria-hidden="true"><circle cx="2" cy="2" r="1.2"/><circle cx="6" cy="2" r="1.2"/><circle cx="2" cy="6" r="1.2"/><circle cx="6" cy="6" r="1.2"/><circle cx="2" cy="10" r="1.2"/><circle cx="6" cy="10" r="1.2"/></svg></span>';
const EYE_OFF = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M3 3l18 18"/><path d="M10.6 5.1A10 10 0 0 1 12 5c6 0 9.5 7 9.5 7a17 17 0 0 1-3 3.8M6.2 6.3A17 17 0 0 0 2.5 12S6 19 12 19a9.6 9.6 0 0 0 4.4-1"/></svg>';
const CHECK = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12l5 5L20 7"/></svg>';

const stage = document.getElementById('stage');
const log = (msg) => invoke('registro', { msg: String(msg) }).catch(() => {});
window.addEventListener('error', (e) => log(`${e.message} (${e.filename}:${e.lineno})`));
window.addEventListener('unhandledrejection', (e) => log(e.reason && e.reason.stack ? e.reason.stack : e.reason));

// ── formato ──────────────────────────────────────────────────────────────────
const fmt = (n) => String(Math.round(n)).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
const dur = (s) => Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0');
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const initials = (name) => { const w = name.trim().split(/\s+/); return (w.length > 1 ? w[0][0] + w[1][0] : name.slice(0, 2)).toUpperCase(); };
const hashColor = (name) => FALLBACK[[...name].reduce((a, c) => a + c.codePointAt(0), 0) % FALLBACK.length];
function lighten(hex, k) {
  const n = parseInt(hex.slice(1), 16);
  const mix = (c) => Math.round(c + (255 - c) * k);
  return `rgb(${mix(n >> 16)},${mix((n >> 8) & 255)},${mix(n & 255)})`;
}

// ── estado ───────────────────────────────────────────────────────────────────
function defaults() {
  const y0 = 56;
  return {
    combate: { x: 24, y: y0, scale: 1, show: true },
    monstruos: { x: 24, y: y0 + 92, scale: 1, show: true },
    medidor: { x: 24, y: y0 + 236, scale: 1, show: true },
    caza: { x: 24, y: y0 + 600, scale: 1, show: true },
    enemigos: { x: window.innerWidth - 24, y: y0, scale: 1, show: true }, // x = borde derecho
  };
}

const cfg = { modules: defaults(), solo_aliados: true, nombres: true, paso: false, opacidad: 1, equipo: null, pantalla: null };
const S = { edit: false, view: null, pinned: null, tab: 0, open: null, foe: null, menu: null, drag: null, lastFight: null, juego: true };

let saveTimer = null;
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => invoke('guardar_ajustes', { json: JSON.stringify(cfg, null, 2) }).catch(() => {}), 300);
}

let busy = false, again = false;
async function refresh() {
  if (busy) { again = true; return; }
  busy = true;
  try {
    const v = await invoke('vista', { req: { equipo: cfg.equipo, combate: S.pinned, actual: S.view && S.view.fight ? S.view.fight.id : null, solo_aliados: cfg.solo_aliados } });
    if (v.following) S.pinned = null;
    if (cfg.equipo && !v.team) { cfg.equipo = null; save(); }
    const id = v.fight ? v.fight.id : null;
    if (id !== S.lastFight) { S.lastFight = id; S.open = null; S.foe = null; }
    S.view = v;
    render();
  } catch (e) {
    console.error(e);
  } finally {
    busy = false;
    if (again) { again = false; refresh(); }
  }
}

// ── módulos ──────────────────────────────────────────────────────────────────
function tag(label) { return `<span class="tag">${S.edit ? GRIP : ''}${esc(label)}</span>`; }

function combate() {
  const v = S.view, f = v && v.fight;
  const teams = v ? v.teams : [];
  const team = cfg.equipo && teams.find((t) => t.key === cfg.equipo);
  const liveOthers = teams.filter((t) => t.live).length;
  const chip = (teams.length > 1 || cfg.equipo)
    ? `<button class="team" data-act="teams" title="Elegir qué cuenta seguir">${liveOthers > 1 ? '<span class="team-dot"></span>' : ''}${esc(team ? team.label : 'Todas las cuentas')}</button>` : '';
  if (!f) {
    return `<div class="pill"><span class="live"></span><span class="ol">Esperando combate</span><span class="muted ol">${esc(v ? v.reading : 'arrancando…')}</span>${chip}</div>`;
  }
  const state = (f.ended ? 'terminado' : 'en curso') + (S.pinned ? ' · fijado' : '');
  return `<div class="pill"><span class="live${f.ended ? '' : ' live-on'}"></span>` +
    `<span class="ol">Combate ${f.n}/${f.total}</span><span class="muted ol">${dur(f.elapsed)} · ${state}</span>${chip}` +
    `<button class="arrow" data-act="prevFight" aria-label="Combate anterior">‹</button>` +
    `<button class="arrow" data-act="nextFight" aria-label="Combate siguiente">›</button></div>`;
}

function monstruos() {
  const f = S.view && S.view.fight;
  const hitters = f ? f.foes.filter((x) => x.dealt > 0).sort((a, b) => b.dealt - a.dealt).slice(0, 5) : [];
  const chips = hitters.map((h) => `<div class="chip"><span class="chip-mono">${h.img ? `<img class="chip-img" src="${asset(h.img, true)}" alt="">` : esc(initials(h.name))}</span><span class="chip-val ol">${fmt(h.dealt)}</span></div>`).join('');
  return `<div class="tagrow">${tag('Daño de monstruos')}</div><div class="chips"><span class="count ol">${hitters.length}</span>` +
    (hitters.length ? chips : '<span class="empty ol">Nadie te ha pegado todavía</span>') + '</div>';
}

function emb(r) {
  const col = r.color || hashColor(r.actor);
  if (r.img && r.breed != null) return `<span class="emb" style="background:${col}"><img class="emb-img" src="${asset(r.img)}" alt=""></span>`;
  if (r.img) return `<span class="emb" style="background:#2b223f"><img class="emb-mob" src="${asset(r.img, true)}" alt=""></span>`;
  return `<span class="emb" style="background:${col}">${esc(initials(r.actor))}</span>`;
}

function medidor() {
  const [, label, word] = TABS[S.tab];
  const dots = TABS.map((t, i) => `<button class="tdot${i === S.tab ? ' tdot-on' : ''}" data-act="tab" data-i="${i}" aria-label="${t[1]}"></button>`).join('');
  let html = `<div class="tagrow">${tag(label)}<button class="arrow" data-act="prevTab" aria-label="Pestaña anterior">‹</button><div class="tdots">${dots}</div><button class="arrow" data-act="nextTab" aria-label="Pestaña siguiente">›</button></div><div class="rows">`;
  const f = S.view && S.view.fight;
  const rows = f ? f.tabs[S.tab] : [];
  if (!rows.length) {
    html += `<div class="empty ol">${f ? `Nadie tiene ${word} en este combate` : 'Esperando combate…'}</div>`;
  }
  const total = rows.reduce((a, r) => a + r.total, 0) || 1;
  rows.forEach((r, i) => {
    const col = r.color || hashColor(r.actor);
    const rank = i < 3 ? `<span class="medal m${i + 1}">${i + 1}</span>` : `<span class="rk ol">${i + 1}°</span>`;
    const who = cfg.nombres ? `<span class="who ol">${esc(r.actor)} · ${Math.round(100 * r.total / total)}%</span>` : '';
    html += `<div><button class="row" data-act="row" data-actor="${esc(r.actor)}">${emb(r)}${rank}<span class="val ol" style="color:${lighten(col, 0.45)}">${fmt(r.total)}</span>${who}</button>`;
    if (S.open === r.actor) {
      const head = r.turns ? `${fmt(Math.floor(r.total / r.turns))} por turno · ${r.turns} turno${r.turns !== 1 ? 's' : ''}` : (r.class || 'Detalle');
      html += `<div class="detail"><div class="d-head">${esc(head)}</div>` +
        r.sources.map(([k, val]) => `<div class="d-row"><span class="d-name">${esc(k)}</span><span>${fmt(val)}</span><span class="d-pct">${Math.round(100 * val / (r.total || 1))}%</span></div>`).join('') + '</div>';
    }
    html += '</div>';
  });
  return html + '</div>';
}

function caza() {
  const h = S.view && S.view.hunt;
  if (!h) return '<div class="caza"><span class="caza-s ol" style="color:#c9c1e8">Sin caza Modulox hoy</span></div>';
  const band = h.min ? `${h.min}–${h.max}` : '—';
  const extra = [h.boss, h.tokens ? `${h.tokens} fichas` : null].filter(Boolean).join(' · ');
  return `<div class="caza"><span class="caza-k ol">FRANJA</span><span class="caza-v ol">${band}</span><span class="caza-s ol">${esc(extra)}</span></div>`;
}

function selectedFoe(f) {
  if (!f || !f.foes.length) return null;
  const pick = f.foes.find((x) => x.name === S.foe);
  if (pick) return pick;
  const hunt = S.view.hunt && S.view.hunt.boss;
  return f.foes.find((x) => x.boss) || f.foes.find((x) => hunt && x.name === hunt) || f.foes[0];
}

function enemigos() {
  const f = S.view && S.view.fight;
  if (!f || !f.foes.length) return '<div class="empty ol">Sin enemigos todavía</div>';
  const sel = selectedFoe(f);
  const top = Math.max(...f.foes.map((x) => x.received)) || 1;
  const total = f.foes.reduce((a, x) => a + x.received, 0) || 1;
  const tiles = f.foes.map((x) => `<button class="foe${x === sel ? ' foe-on' : ''}" data-act="foe" data-name="${esc(x.name)}" title="${esc(x.name)}">` +
    (x.img ? `<img class="foe-img" src="${asset(x.img, true)}" alt="">` : `<span class="mono">${esc(initials(x.name))}</span>`) +
    `<span class="foe-val">${Math.round(100 * x.received / total)}%</span><span class="hp" style="width:calc(${Math.max(6, 100 * x.received / top)}% - 4px)"></span></button>`).join('');
  const card = `<div class="boss"><div><div class="boss-name ol">${esc(sel.name)}</div><div class="boss-sub">Recibió ${fmt(sel.received)} · hizo ${fmt(sel.dealt)}</div></div>` +
    `<span class="boss-mono">${sel.img ? `<img class="boss-img" src="${asset(sel.img, true)}" alt="">` : `<span class="mono">${esc(initials(sel.name))}</span>`}</span></div>`;
  return `<div class="foes">${tiles}${card}</div>`;
}

const BODY = { combate, monstruos, medidor, caza, enemigos };

// ── edición y menús ──────────────────────────────────────────────────────────
function editBar(id, title) {
  return `<div class="edit-bar"><span>${esc(title)}</span>` +
    `<button class="eb-btn" data-act="smaller" data-id="${id}" aria-label="Más pequeño">A−</button>` +
    `<button class="eb-btn" data-act="bigger" data-id="${id}" aria-label="Más grande">A+</button>` +
    `<button class="eb-btn" data-act="hide" data-id="${id}" aria-label="Ocultar módulo">${EYE_OFF}</button></div>`;
}

function toolbar() {
  const chips = MODS.map(([id, label]) => {
    const on = cfg.modules[id].show;
    return `<button class="tb-chip${on ? ' tb-chip-on' : ''}" data-act="toggleMod" data-id="${id}" aria-pressed="${on}">${on ? CHECK : ''}${esc(label)}</button>`;
  }).join('');
  return '<div class="hint">Arrastra cada módulo · rueda del ratón para cambiar el tamaño · clic derecho para más opciones</div>' +
    `<div class="toolbar"><span class="tb-title">Editar diseño</span><span class="tb-sep"></span>${chips}<span class="tb-sep"></span>` +
    '<button class="tb-btn" data-act="reset">Restablecer</button><button class="tb-btn tb-main" data-act="done">Listo, fijar</button></div>';
}

function item(act, label, opts = {}) {
  const check = opts.check === undefined ? '' : `<span class="mi-check">${opts.check ? CHECK : ''}</span>`;
  const sub = opts.sub ? `<span class="mi-sub">${esc(opts.sub)}</span>` : '';
  return `<button class="mi" data-act="${act}"${opts.data || ''}>${check}${esc(label)}${sub}</button>`;
}

function teamItems() {
  const v = S.view;
  let html = '<div class="mh">Cuenta a seguir</div>' + item('setTeam', 'Todas las cuentas', { check: !cfg.equipo, sub: 'sigue el último combate', data: ' data-key=""' });
  (v ? v.teams : []).forEach((t) => {
    const label = t.names.length <= 3 ? t.names.join(' · ') : `${t.names.length} personajes (${t.names.slice(0, 2).join(', ')}…)`;
    html += item('setTeam', label, { check: cfg.equipo === t.key, sub: t.live ? 'en combate' : '', data: ` data-key="${esc(t.key)}" title="${esc(t.names.join(', '))}"` });
  });
  return html;
}

function menuHtml() {
  const m = S.menu;
  let html;
  if (m.kind === 'teams') {
    html = teamItems();
  } else if (m.kind === 'screens') {
    html = '<div class="mh">Pantalla del overlay</div>' + (m.screens || []).map((s) =>
      item('useScreen', s.name || 'Pantalla', { check: s.current, sub: `${s.width}×${s.height}`, data: ` data-name="${esc(s.name)}"` })).join('');
  } else {
    html = item('toggleEdit', S.edit ? 'Terminar de editar' : 'Editar diseño') + '<div class="ms"></div>' + teamItems() + '<div class="ms"></div>' +
      item('allies', 'Solo aliados', { check: cfg.solo_aliados }) +
      item('names', 'Mostrar nombres', { check: cfg.nombres }) +
      item('pass', 'Dejar pasar los clics al juego', { check: cfg.paso }) +
      [1, 0.85, 0.7].map((o) => item('opacity', `Opacidad ${Math.round(o * 100)}%`, { check: Math.abs(cfg.opacidad - o) < 0.01, data: ` data-v="${o}"` })).join('') +
      item('screens', 'Cambiar de pantalla…') + '<div class="ms"></div>' + item('quit', 'Salir del overlay');
  }
  return `<div class="menu" style="left:${m.x}px;top:${m.y}px">${html}</div>`;
}

function openMenu(kind, x, y, extra) {
  S.menu = Object.assign({ kind, x, y }, extra || {});
  render();
  const el = stage.querySelector('.menu');
  if (el) { // que no se salga de la pantalla
    const r = el.getBoundingClientRect();
    S.menu.x = Math.max(8, Math.min(S.menu.x, window.innerWidth - r.width - 8));
    S.menu.y = Math.max(8, Math.min(S.menu.y, window.innerHeight - r.height - 8));
    el.style.left = S.menu.x + 'px';
    el.style.top = S.menu.y + 'px';
    sendZones();
  }
}

function setEdit(on) {
  S.edit = on;
  S.menu = null;
  if (!on) save();
  render();
}

// ── dibujo ───────────────────────────────────────────────────────────────────
function render() {
  const W = window.innerWidth, H = window.innerHeight;
  // fuera de Wakfu no se dibuja nada (salvo editando el diseño)
  if (!S.juego && !S.edit) {
    S.menu = null;
    stage.innerHTML = '';
    sendZones();
    return;
  }
  let html = S.edit ? '<div class="dim"></div>' : '';
  for (const [id, title] of MODS) {
    const m = cfg.modules[id];
    if (!m.show) continue;
    const right = id === 'enemigos';
    m.x = Math.max(right ? 80 : 0, Math.min(m.x, right ? W : W - 60));
    m.y = Math.max(0, Math.min(m.y, H - 40));
    const pos = right ? `right:${W - m.x}px` : `left:${m.x}px`;
    const cls = 'mod' + (right ? ' right' : '') + (S.edit ? ' mod-edit' : '') + (S.drag && S.drag.id === id ? ' mod-drag' : '');
    html += `<div class="${cls}" data-mod="${id}" style="${pos};top:${m.y}px;transform:scale(${m.scale});opacity:${S.edit ? 1 : cfg.opacidad}">` +
      (S.edit ? editBar(id, title) : '') + BODY[id]() + '</div>';
  }
  if (S.edit) html += toolbar();
  if (S.menu) html += menuHtml();
  stage.innerHTML = html;
  sendZones();
}

let lastZones = '';
function sendZones() {
  const rects = [];
  stage.querySelectorAll('.mod, .menu, .toolbar').forEach((el) => {
    const r = el.getBoundingClientRect();
    rects.push([r.left - 6, r.top - 6, r.width + 12, r.height + 12]);
  });
  const todo = S.edit || !!S.menu;
  const key = JSON.stringify([rects.map((r) => r.map(Math.round)), todo, cfg.paso]);
  if (key === lastZones) return;
  lastZones = key;
  invoke('zonas', { rects, todo, paso: cfg.paso }).catch((e) => log('zonas: ' + e));
}

// ── acciones ─────────────────────────────────────────────────────────────────
function stepFight(d) {
  const v = S.view;
  if (!v || !v.fight) return;
  const i = v.ids.indexOf(v.fight.id);
  const j = i + d;
  if (j < 0) return;
  S.pinned = j >= v.ids.length - 1 ? null : v.ids[j]; // pasar del último vuelve a seguir el combate actual
  refresh();
}

function scaleBy(id, d) {
  const m = cfg.modules[id];
  m.scale = Math.max(0.7, Math.min(1.6, Math.round((m.scale + d) * 10) / 10));
  save();
  render();
}

const ACTIONS = {
  prevFight: () => stepFight(-1),
  nextFight: () => stepFight(1),
  prevTab: () => { S.tab = (S.tab + 3) % 4; S.open = null; render(); },
  nextTab: () => { S.tab = (S.tab + 1) % 4; S.open = null; render(); },
  tab: (d) => { S.tab = +d.i; S.open = null; render(); },
  row: (d) => { S.open = S.open === d.actor ? null : d.actor; render(); },
  foe: (d) => { S.foe = d.name; render(); },
  teams: (d, el) => { const r = el.getBoundingClientRect(); openMenu('teams', r.left, r.bottom + 6); },
  setTeam: (d) => { cfg.equipo = d.key || null; S.pinned = null; S.menu = null; save(); refresh(); },
  smaller: (d) => scaleBy(d.id, -0.1),
  bigger: (d) => scaleBy(d.id, 0.1),
  hide: (d) => { cfg.modules[d.id].show = false; save(); render(); },
  toggleMod: (d) => { const m = cfg.modules[d.id]; m.show = !m.show; save(); render(); },
  reset: () => { cfg.modules = defaults(); save(); render(); },
  done: () => setEdit(false),
  toggleEdit: () => setEdit(!S.edit),
  allies: () => { cfg.solo_aliados = !cfg.solo_aliados; S.menu = null; save(); refresh(); },
  names: () => { cfg.nombres = !cfg.nombres; S.menu = null; save(); render(); },
  pass: () => { cfg.paso = !cfg.paso; S.menu = null; save(); render(); },
  opacity: (d) => { cfg.opacidad = +d.v; S.menu = null; save(); render(); },
  screens: async () => { const m = S.menu; const screens = await invoke('pantallas').catch(() => []); openMenu('screens', m.x, m.y, { screens }); },
  useScreen: (d) => { cfg.pantalla = d.name; S.menu = null; save(); invoke('usar_pantalla', { name: d.name }); setTimeout(render, 300); },
  quit: () => invoke('salir'),
};

stage.addEventListener('click', (e) => {
  const el = e.target.closest('[data-act]');
  if (!el) {
    if (S.menu && !e.target.closest('.menu')) { S.menu = null; render(); }
    return;
  }
  if (S.drag && S.drag.moved) return;
  const fn = ACTIONS[el.dataset.act];
  if (fn) {
    if (S.menu && !el.closest('.menu') && el.dataset.act !== 'teams') S.menu = null;
    fn(el.dataset, el);
  }
});

stage.addEventListener('contextmenu', (e) => {
  e.preventDefault();
  if (S.edit || e.target.closest('.mod')) openMenu('main', e.clientX, e.clientY);
});

stage.addEventListener('pointerdown', (e) => {
  if (!S.edit || e.button !== 0 || e.target.closest('button, .menu, .toolbar')) return;
  const mod = e.target.closest('.mod');
  if (!mod) return;
  const id = mod.dataset.mod;
  const m = cfg.modules[id];
  S.drag = { id, sx: e.clientX, sy: e.clientY, ox: m.x, oy: m.y, moved: false };
  stage.setPointerCapture(e.pointerId);
  render();
});

stage.addEventListener('pointermove', (e) => {
  const d = S.drag;
  if (!d) return;
  const dx = e.clientX - d.sx, dy = e.clientY - d.sy;
  if (Math.abs(dx) + Math.abs(dy) > 3) d.moved = true;
  const m = cfg.modules[d.id];
  m.x = Math.round(d.ox + dx);
  m.y = Math.round(d.oy + dy);
  const el = stage.querySelector(`[data-mod="${d.id}"]`);
  if (el) {
    if (d.id === 'enemigos') el.style.right = (window.innerWidth - m.x) + 'px'; else el.style.left = m.x + 'px';
    el.style.top = m.y + 'px';
  }
});

stage.addEventListener('pointerup', () => {
  if (!S.drag) return;
  const moved = S.drag.moved;
  setTimeout(() => { S.drag = null; render(); }, 0);
  if (moved) save();
});

stage.addEventListener('wheel', (e) => {
  if (!S.edit) return;
  const mod = e.target.closest('.mod');
  if (!mod) return;
  e.preventDefault();
  scaleBy(mod.dataset.mod, e.deltaY < 0 ? 0.1 : -0.1);
}, { passive: false });

window.addEventListener('resize', render);

// ── arranque ─────────────────────────────────────────────────────────────────
async function start() {
  try {
    const saved = JSON.parse((await invoke('ajustes')) || 'null');
    if (saved) {
      const base = defaults();
      Object.assign(cfg, saved);
      cfg.modules = Object.fromEntries(MODS.map(([id]) => [id, Object.assign({}, base[id], (saved.modules || {})[id] || {})]));
    }
  } catch (e) { /* sin ajustes guardados: disposición por defecto */ }
  if (new URLSearchParams(location.search).has('editar')) S.edit = true;
  S.juego = TAURI ? await invoke('en_juego').catch(() => true) : true;
  render();
  if (TAURI) {
    TAURI.event.listen('juego', (e) => { S.juego = !!e.payload; render(); });
    TAURI.event.listen('cambio', refresh);
    TAURI.event.listen('menu', (e) => {
      if (e.payload === 'editar') setEdit(!S.edit);
      if (e.payload === 'paso') { cfg.paso = !cfg.paso; save(); render(); }
    });
    TAURI.event.listen('pantalla', (e) => { cfg.pantalla = e.payload; save(); setTimeout(render, 300); });
  }
  await refresh();
  await Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 3000))]);
  const f = S.view && S.view.fight;
  log(`lista: ${window.innerWidth}×${window.innerHeight}, letra ${document.fonts.check('600 14px Fredoka') ? 'Fredoka' : 'del sistema'}, ` +
    (f ? `combate ${f.n}/${f.total} con ${f.tabs[0].length} filas` : 'sin combates') + `, ${S.view ? S.view.teams.length : 0} equipos`);
}

start();
