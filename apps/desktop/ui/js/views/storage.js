// Stockage : répartition de l'espace disque, mesurée catégorie par catégorie.

import { api, isMock } from '../api.js';
import { state, emit } from '../store.js';
import { formatSize, formatCount, splitPath } from '../format.js';
import { h, button, spinner, svgIcon } from '../ui.js';

// ---------- Cache module : un retour sur la vue est instantané ----------
const store = {
  gen: 0,
  overview: undefined, // undefined = pas encore connu, null = indisponible
  categories: null,
  results: new Map(), // id -> { status: 'done' | 'error', data }
  started: false,
};
const subscribers = new Set();
const notify = (evt) => subscribers.forEach((fn) => fn(evt));

const ICONS = {
  applications: 'apps', documents: 'logs', downloads: 'installationFiles', media: 'folder',
  appData: 'remains', caches: 'caches', developer: 'unwantedFiles', trash: 'trash',
};
const catIcon = (id) => ICONS[id] || 'folder';
const SLOTS = 8;

const nfPct = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 1 });
const pct = (v, total) => (total > 0 ? v / total * 100 : 0);
const fmtPct = (p) => `${p > 0 && p < 0.1 ? '< 0,1' : nfPct.format(p)} %`;

function isEmpty(cat, res) {
  return res?.status === 'done' && (!res.data.size || res.data.size <= 0);
}

async function start() {
  const gen = ++store.gen;
  store.started = true;
  store.results.clear();
  store.categories = null;
  store.overview = undefined;
  notify({ type: 'reset' });

  api.diskOverview().then((o) => {
    if (gen !== store.gen) return;
    store.overview = o || null;
    if (o) { state.disk = o; emit('storage-overview', o); }
    notify({ type: 'overview' });
  }).catch(() => { if (gen === store.gen) { store.overview = null; notify({ type: 'overview' }); } });

  let cats = [];
  try { cats = await api.storageCategories(); } catch { cats = []; }
  if (gen !== store.gen) return;
  store.categories = cats;
  notify({ type: 'categories' });

  // Mesures lancées en parallèle, chacune se range quand elle arrive.
  for (const c of cats) {
    api.storageMeasure(c.id).then((data) => ({ status: 'done', data }), () => ({ status: 'error' })).then((r) => {
      if (gen !== store.gen) return;
      store.results.set(c.id, r);
      notify({ type: 'result', id: c.id });
    });
  }
}

const allDone = () => !!store.categories && store.categories.every((c) => store.results.has(c.id));

export function mountStorage(el) {
  let alive = true;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const open = new Set();
  if (isMock) { const o = new URLSearchParams(location.search).get('open'); if (o) o.split(',').forEach((x) => open.add(x)); }

  const refreshBtn = button('Actualiser', { iconName: 'refresh', attrs: { 'data-refresh': '', title: 'Actualiser (⌘R)' }, onClick: () => start() });
  const sub = h('p', { class: 'view-sub' }, ' ');
  const hero = h('div', { class: 'st-hero' });
  const status = h('p', { class: 'st-status', role: 'status' });
  const bar = h('div', { class: 'st-bar', role: 'img' });
  const barTrack = h('div', { class: 'st-bar-track' });
  bar.append(barTrack);
  const legend = h('ul', { class: 'st-legend', role: 'list', 'aria-label': 'Légende' });
  const list = h('ul', { class: 'st-list', role: 'list', 'aria-label': 'Catégories' });
  const tip = h('div', { class: 'st-tip', role: 'presentation', 'aria-hidden': 'true', hidden: true });
  const body = h('div', { class: 'scroll st-body' },
    h('div', { class: 'st-wrap' }, hero, status, bar, legend, list));

  el.replaceChildren(h('section', { class: 'pane pane--full st-view' },
    h('header', { class: 'view-head', 'data-tauri-drag-region': '' },
      h('div', { class: 'view-head-text' }, h('h1', { class: 'view-title' }, 'Stockage'), sub),
      h('div', { class: 'view-head-actions' }, refreshBtn)),
    body, tip));

  const segs = new Map(); // id -> élément segment (persistant, pour animer la largeur)
  const rows = new Map(); // id -> { li, ... }
  let systemSeg = null;
  let freeSeg = null;
  let sortedOnce = false;
  let instant = false;

  const colorOf = (i) => `var(--st-${(i % SLOTS) + 1})`;
  const cats = () => store.categories || [];
  const idx = (id) => cats().findIndex((c) => c.id === id);

  // Segments mesurés (ordre du contrat) + système.
  function parts() {
    const o = store.overview;
    const out = [];
    cats().forEach((c, i) => {
      const r = store.results.get(c.id);
      if (r?.status === 'done' && r.data.size > 0) out.push({ id: c.id, label: c.label, size: r.data.size, color: colorOf(i) });
    });
    if (o && allDone()) {
      const sum = out.reduce((s, p) => s + p.size, 0);
      const sys = Math.max(0, o.total - o.available - sum);
      if (sys > 0) out.push({ id: '__sys', label: 'Système et autres', size: sys, color: 'var(--st-sys)' });
    }
    return out;
  }

  // ---------- En-tête chiffré ----------
  function renderHero() {
    const o = store.overview;
    if (o === undefined) { hero.replaceChildren(h('div', { class: 'st-skel st-skel--hero' })); sub.textContent = ' '; return; }
    if (o === null) {
      sub.textContent = 'Disque de démarrage';
      hero.replaceChildren(h('p', { class: 'st-unavail' }, 'L’espace disque n’est pas disponible pour le moment.'));
      return;
    }
    sub.textContent = o.name;
    const [v, unit] = formatSize(o.available).split(' ');
    hero.replaceChildren(
      h('span', { class: 'st-free num' }, v, h('span', { class: 'st-free-unit' }, ` ${unit}`)),
      h('span', { class: 'st-free-label' }, 'libres'),
      h('span', { class: 'st-of num' }, `sur ${formatSize(o.total)}`));
  }

  // ---------- Barre ----------
  function mkSeg(id) {
    const s = h('div', { class: 'st-seg', dataset: { id }, style: 'width:0%' });
    s.addEventListener('pointerenter', (e) => showTip(id, e));
    s.addEventListener('pointermove', (e) => moveTip(e));
    s.addEventListener('pointerleave', hideTip);
    return s;
  }

  function renderBar() {
    const o = store.overview;
    bar.hidden = !o;
    legend.hidden = !o;
    if (!o) return;
    const ps = parts();
    const want = new Set(ps.map((p) => p.id));
    for (const [id, s] of segs) if (!want.has(id)) { s.remove(); segs.delete(id); if (id === '__sys') systemSeg = null; }
    let ref = null;
    for (const p of ps) {
      let s = segs.get(p.id);
      const fresh = !s;
      if (fresh) { s = mkSeg(p.id); segs.set(p.id, s); }
      if (p.id === '__sys') systemSeg = s;
      s.style.setProperty('--c', p.color);
      s.dataset.label = p.label;
      s.dataset.size = p.size;
      if (s.parentNode !== barTrack || s.previousSibling !== ref) barTrack.insertBefore(s, ref ? ref.nextSibling : barTrack.firstChild);
      ref = s;
      const w = `${pct(p.size, o.total)}%`;
      if (fresh && !reduced && !instant) { void s.offsetWidth; requestAnimationFrame(() => { s.style.width = w; }); } else s.style.width = w;
    }
    if (!freeSeg) {
      freeSeg = h('div', { class: 'st-seg st-seg--free', dataset: { id: '__free' } });
      freeSeg.addEventListener('pointerenter', (e) => showTip('__free', e));
      freeSeg.addEventListener('pointermove', (e) => moveTip(e));
      freeSeg.addEventListener('pointerleave', hideTip);
    }
    barTrack.append(freeSeg);

    const free = o.available;
    const summary = ps.map((p) => `${p.label} ${formatSize(p.size)}`).concat(`Libre ${formatSize(free)}`).join(', ');
    bar.setAttribute('aria-label', `Répartition du disque, ${formatSize(o.total)} au total : ${summary}.`);

    legend.replaceChildren(...ps.map((p) => legendItem(p.label, p.size, p.color)), legendItem('Libre', free, null));
  }

  function legendItem(label, size, color) {
    return h('li', { class: 'st-legend-item' },
      h('span', { class: `st-dot${color ? '' : ' st-dot--free'}`, style: color ? `--c:${color}` : null, 'aria-hidden': 'true' }),
      h('span', { class: 'st-legend-name' }, label),
      h('span', { class: 'st-legend-size num' }, formatSize(size)));
  }

  // ---------- Infobulle ----------
  function tipInfo(id) {
    const o = store.overview;
    if (!o) return null;
    if (id === '__free') return { label: 'Libre', size: o.available };
    const s = segs.get(id);
    return s ? { label: s.dataset.label, size: Number(s.dataset.size) } : null;
  }
  function showTip(id, e) {
    const info = tipInfo(id);
    if (!info) return;
    tip.replaceChildren(h('span', { class: 'st-tip-name' }, info.label),
      h('span', { class: 'st-tip-val num' }, `${formatSize(info.size)} · ${fmtPct(pct(info.size, store.overview.total))}`));
    tip.hidden = false;
    moveTip(e);
  }
  function moveTip(e) {
    const r = tip.getBoundingClientRect();
    const x = Math.min(Math.max(8, e.clientX - r.width / 2), innerWidth - r.width - 8);
    tip.style.left = `${x}px`;
    tip.style.top = `${e.clientY - r.height - 14}px`;
  }
  function hideTip() { tip.hidden = true; }

  function highlight(id) {
    bar.classList.toggle('has-hl', !!id);
    for (const [sid, s] of segs) s.classList.toggle('is-hl', sid === id);
  }

  // ---------- Statut ----------
  function renderStatus() {
    status.replaceChildren();
    if (!store.categories) { status.hidden = false; status.append(spinner('Préparation'), h('span', null, 'Préparation de la mesure…')); return; }
    const total = cats().length;
    const done = cats().filter((c) => store.results.has(c.id)).length;
    status.hidden = done === total;
    if (done < total) status.append(spinner('Mesure en cours'), h('span', { class: 'num' }, `Mesure en cours… ${done} sur ${total}`));
  }

  // ---------- Liste ----------
  function actionFor(c) {
    if (c.id === 'caches') return button('Nettoyer', { size: 'sm', onClick: () => { location.hash = '#/tool/caches'; } });
    if (c.id === 'applications' || c.id === 'apps') {
      return h('a', { class: 'btn btn--secondary btn--sm', href: '#/apps' }, h('span', null, 'Voir les apps'));
    }
    return null;
  }

  function buildRow(c) {
    const i = idx(c.id);
    const toggle = h('button', { type: 'button', class: 'st-toggle', 'aria-expanded': 'false', 'aria-controls': `st-panel-${c.id}` });
    const panelInner = h('div', { class: 'st-panel-inner' });
    const panel = h('div', { class: 'st-panel', id: `st-panel-${c.id}`, role: 'region', 'aria-label': `Plus gros éléments, ${c.label}` }, panelInner);
    const act = actionFor(c);
    const li = h('li', { class: 'st-row', dataset: { id: c.id }, style: `--c:${colorOf(i)}` },
      h('div', { class: 'st-line' }, toggle, h('div', { class: 'st-act' }, act)), panel);
    toggle.addEventListener('click', () => {
      if (toggle.disabled) return;
      setOpen(c.id, !open.has(c.id));
    });
    toggle.addEventListener('keydown', (e) => {
      if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
      const all = [...list.querySelectorAll('.st-toggle:not(:disabled)')];
      const n = all.indexOf(toggle) + (e.key === 'ArrowDown' ? 1 : -1);
      if (all[n]) { e.preventDefault(); all[n].focus(); }
    });
    li.addEventListener('pointerenter', () => highlight(c.id));
    li.addEventListener('pointerleave', () => highlight(null));
    toggle.addEventListener('focus', () => highlight(c.id));
    toggle.addEventListener('blur', () => highlight(null));
    const row = { li, toggle, panel, panelInner, filled: null };
    rows.set(c.id, row);
    return row;
  }

  function setOpen(id, v) {
    const row = rows.get(id);
    if (!row) return;
    if (v) open.add(id); else open.delete(id);
    row.li.classList.toggle('is-open', v);
    row.toggle.setAttribute('aria-expanded', String(v));
  }

  function fillRow(c) {
    const row = rows.get(c.id) || buildRow(c);
    const r = store.results.get(c.id);
    // La largeur des mini-barres dépend de la plus grosse catégorie : on redessine quand elle change.
    const maxSize = Math.max(0, ...cats().map((x) => store.results.get(x.id)?.data?.size || 0));
    const sig = r ? `${r.status}:${r.data?.size}:${maxSize}` : 'pending';
    if (row.filled === sig) return;
    row.filled = sig;
    const { toggle, panelInner, li } = row;
    const iconEl = h('span', { class: 'st-icon', html: svgIcon(catIcon(c.id), 15).innerHTML, 'aria-hidden': 'true' });
    const name = (sub) => h('span', { class: 'st-name' }, h('span', { class: 'st-name-main' }, c.label), sub && h('span', { class: 'st-name-sub' }, sub));
    const dot = h('span', { class: 'st-dot', 'aria-hidden': 'true' });

    li.classList.toggle('is-pending', !r);
    li.classList.toggle('is-empty', isEmpty(c, r));
    li.classList.toggle('is-error', r?.status === 'error');

    if (!r) {
      toggle.disabled = true;
      toggle.setAttribute('aria-label', `${c.label}, mesure en cours`);
      toggle.replaceChildren(dot, iconEl, name(h('span', { class: 'st-skel st-skel--sub' })),
        h('span', { class: 'st-mini' }, h('span', { class: 'st-skel st-skel--mini' })),
        h('span', { class: 'st-size' }, spinner(`Mesure de ${c.label}`), h('span', { class: 'st-skel st-skel--size' })),
        h('span', { class: 'st-chev' }));
      panelInner.replaceChildren();
      return;
    }
    if (r.status === 'error') {
      toggle.disabled = true;
      toggle.setAttribute('aria-label', `${c.label}, mesure impossible`);
      toggle.replaceChildren(dot, iconEl, name('Mesure impossible'), h('span', { class: 'st-mini' }), h('span', { class: 'st-size st-size--muted' }, '—'), h('span', { class: 'st-chev' }));
      setOpen(c.id, false);
      return;
    }
    const d = r.data;
    const empty = !d.size || d.size <= 0;
    toggle.disabled = empty;
    toggle.setAttribute('aria-label', empty ? `${c.label}, vide` : `${c.label}, ${formatSize(d.size)}, ${formatCount(d.count, 'élément')}`);
    const w = maxSize > 0 ? Math.max(1.5, d.size / maxSize * 100) : 0;
    toggle.replaceChildren(dot, iconEl,
      name(empty ? 'Vide' : formatCount(d.count, 'élément')),
      h('span', { class: 'st-mini', 'aria-hidden': 'true' }, !empty && h('span', { class: 'st-mini-fill', style: `width:${w}%` })),
      h('span', { class: 'st-size num' }, empty ? '—' : formatSize(d.size)),
      h('span', { class: 'st-chev', html: empty ? '' : svgIcon('chevron', 12).innerHTML, 'aria-hidden': 'true' }));

    panelInner.replaceChildren();
    if (!empty) {
      if (c.id === 'trash') panelInner.append(h('p', { class: 'st-note' }, 'Videz la corbeille depuis le Finder.'));
      const top = (d.top || []).slice(0, 8);
      if (top.length) {
        panelInner.append(h('ul', { class: 'st-top', role: 'list' }, top.map((t) => {
          const p = splitPath(t.path);
          return h('li', { class: 'st-top-row' },
            h('span', { class: 'st-top-text' },
              h('span', { class: 'st-top-name', title: t.name }, t.name),
              h('span', { class: 'st-top-dir', title: t.path }, p.dir)),
            h('span', { class: 'st-top-size num' }, formatSize(t.size)),
            h('button', { type: 'button', class: 'st-reveal', 'aria-label': `Afficher ${t.name} dans le Finder`,
              onClick: () => api.reveal(t.path).catch(() => {}) }, 'Afficher dans le Finder'));
        })));
      }
    }
    const want = open.has(c.id) && !empty;
    li.classList.toggle('is-open', want);
    toggle.setAttribute('aria-expanded', String(want));
  }

  function order() {
    const cs = cats();
    if (!allDone()) return cs;
    return [...cs].sort((a, b) => {
      const ea = isEmpty(a, store.results.get(a.id)) || store.results.get(a.id)?.status === 'error';
      const eb = isEmpty(b, store.results.get(b.id)) || store.results.get(b.id)?.status === 'error';
      if (ea !== eb) return ea ? 1 : -1;
      return (store.results.get(b.id)?.data?.size || 0) - (store.results.get(a.id)?.data?.size || 0);
    });
  }

  function renderList() {
    if (!store.categories) {
      list.replaceChildren(...Array.from({ length: 6 }, () => h('li', { class: 'st-row is-pending' },
        h('div', { class: 'st-line' }, h('div', { class: 'st-toggle', 'aria-hidden': 'true' },
          h('span', { class: 'st-dot' }), h('span', { class: 'st-skel st-skel--icon' }),
          h('span', { class: 'st-name' }, h('span', { class: 'st-skel st-skel--name' })), h('span', { class: 'st-mini' }),
          h('span', { class: 'st-size' }, h('span', { class: 'st-skel st-skel--size' })), h('span', { class: 'st-chev' }))))));
      return;
    }
    if (!cats().length) {
      list.replaceChildren(h('li', { class: 'st-empty' }, 'Aucune catégorie à mesurer.'));
      return;
    }
    for (const c of cats()) fillRow(c);
    const sorted = order();
    const ordered = sorted.map((c) => rows.get(c.id).li);
    const needMove = ordered.some((li, i) => list.children[i] !== li);
    if (needMove) {
      const before = new Map(ordered.map((li) => [li, li.getBoundingClientRect().top]));
      list.replaceChildren(...ordered);
      if (allDone() && !sortedOnce && !reduced && list.children.length && before.size) {
        for (const li of ordered) {
          const dy = before.get(li) - li.getBoundingClientRect().top;
          if (dy && li.animate) li.animate([{ transform: `translateY(${dy}px)` }, { transform: 'none' }], { duration: 380, easing: 'cubic-bezier(.2,.8,.2,1)' });
        }
      }
    }
    if (allDone()) sortedOnce = true;
  }

  function renderAll() {
    if (!alive) return;
    renderHero(); renderStatus(); renderBar(); renderList();
  }

  const onEvent = (evt) => {
    if (!alive) return;
    if (evt.type === 'reset') {
      rows.clear(); segs.clear(); barTrack.replaceChildren(); freeSeg = null; sortedOnce = false;
      list.replaceChildren();
    }
    renderAll();
  };
  subscribers.add(onEvent);

  // Cache en mémoire : on rejoue l'état connu sans animation, puis on relance ce qui manque.
  if (!store.started) start();
  else {
    if (allDone()) sortedOnce = true;
    instant = true;
    renderAll();
    instant = false;
  }
  if (!store.started || !store.categories) renderAll();

  return {
    destroy() { alive = false; subscribers.delete(onEvent); hideTip(); },
  };
}
