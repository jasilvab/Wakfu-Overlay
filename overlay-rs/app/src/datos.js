// Base de datos local de la app compañera.
// La app se escribió para la base de datos de los artefactos de claude.ai (`claude.use("db")`).
// En el escritorio se le da lo mismo, pero guardado en ~/.config/wakfu-overlay/datos/<colección>.json.
// Solo se inyecta en la ventana de la app, nunca en el overlay.
(() => {
  if (window.claude) return;
  const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args);
  const clone = (x) => (x === undefined ? undefined : JSON.parse(JSON.stringify(x)));
  const deepMerge = (a, b) => {
    const out = { ...a };
    for (const [k, v] of Object.entries(b)) {
      if (v && typeof v === "object" && v.__delete__ === true) delete out[k];
      else out[k] = v && typeof v === "object" && !Array.isArray(v) && a[k] && typeof a[k] === "object" && !Array.isArray(a[k]) ? deepMerge(a[k], v) : v;
    }
    return out;
  };

  let state = null;
  let loading = null;
  const ready = () => (loading ||= invoke("datos_leer").then((d) => { state = d || {}; }));
  const subs = {};
  const snapshot = (col) => {
    const docs = Object.entries(state[col] || {}).map(([id, d]) => ({ id, exists: true, data: () => clone(d) }));
    return { docs, size: docs.length, empty: docs.length === 0 };
  };
  const notify = (col) => {
    const s = snapshot(col);
    for (const fn of subs[col] || []) { try { fn(s); } catch (e) { console.error(e); } }
  };
  // se guarda una colección entera cada vez (son pocas y pequeñas); en orden, para no pisar un guardado con otro anterior
  let chain = Promise.resolve();
  const persist = (col) => {
    const docs = clone(state[col] || {});
    chain = chain.catch(() => {}).then(() => invoke("datos_guardar", { col, docs }));
    return chain.catch((e) => { throw { code: "unavailable", message: String(e) }; });
  };

  const docRef = (col, id) => ({
    id,
    async get() { await ready(); const d = (state[col] || {})[id]; return { id, exists: d !== undefined, data: () => clone(d) }; },
    async set(body) { await ready(); (state[col] ||= {})[id] = clone(body); notify(col); await persist(col); },
    async update(partial) {
      await ready();
      const cur = (state[col] || {})[id];
      if (cur === undefined) throw { code: "not_found", message: "El documento no existe." };
      state[col][id] = deepMerge(cur, clone(partial));
      notify(col);
      await persist(col);
    },
    async delete() { await ready(); if (state[col]) delete state[col][id]; notify(col); await persist(col); },
  });
  const colRef = (col) => ({
    doc: (id) => docRef(col, id),
    async get() { await ready(); return snapshot(col); },
    onSnapshot(fn, onError) {
      (subs[col] ||= new Set()).add(fn);
      ready().then(() => fn(snapshot(col)), (e) => onError && onError(e));
      return () => subs[col].delete(fn);
    },
  });
  const db = {
    collection: colRef,
    doc(path) { const i = path.lastIndexOf("/"); return docRef(path.slice(0, i), path.slice(i + 1)); },
  };
  window.claude = { use: async (name) => (name === "db" ? db : null) };
})();
