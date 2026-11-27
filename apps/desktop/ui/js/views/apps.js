// Écran Applications : recherche, tri, filtre, sélection multiple, vue partagée.

import { api } from '../api.js';
import { state, on, emit } from '../store.js';
import { SOURCE_FILTERS, SOURCE_LABELS, SORTS } from '../tools.js';
import { formatSize, formatCount, relativeDate } from '../format.js';
import { h, checkbox, setCheck, pill, svgIcon, button, appIcon, spinner, toast } from '../ui.js';
import { uninstallMany } from '../flows.js';
import { mountDetail } from './detail.js';

const SOURCE_TONE = { appStore: 'teal', apple: 'neutral', utility: 'violet', user: 'ochre', other: 'neutral' };
export const appRoute = (path) => '#/apps/' + encodeURIComponent(path);

export async function loadApps() {
  try {
    state.apps = await api.listApps();
  } catch (e) {
    state.apps = [];
    toast("Impossible de lire la liste des apps.", 'red');
  }
  state.appsLoaded = true;
  for (const p of [...state.selected]) if (!state.apps.some((a) => a.path === p)) state.selected.delete(p);
  emit('apps-loaded');
}

function sortApps(list, sort) {
  const coll = new Intl.Collator('fr', { sensitivity: 'base', numeric: true });
  const [key, dir] = sort.split('-');
  const s = dir === 'desc' ? -1 : 1;
  return [...list].sort((a, b) => {
    if (key === 'size') return (a.size - b.size) * s;
    if (key === 'used') return ((a.lastUsed ?? 0) - (b.lastUsed ?? 0)) * s;
    return coll.compare(a.name, b.name) * s;
  });
}

function fold(s) { return s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase(); }

export function mountApps(el, params) {
  const split = !!state.settings?.splitView;
  let currentPath = params.path || null;
  let detail = null;

  // ----- En-tête -----
  const subtitle = h('p', { class: 'view-sub' });
  const refreshBtn = h('button', { type: 'button', class: 'icon-btn icon-btn--framed', title: 'Actualiser la liste (⌘R)', 'data-refresh': '', 'aria-label': 'Actualiser la liste',
    onClick: async () => { refreshBtn.classList.add('is-spinning'); await loadApps(); refreshBtn.classList.remove('is-spinning'); } },
    svgIcon('refresh', 15));
  const header = h('header', { class: 'view-head', 'data-tauri-drag-region': '' },
    h('div', { class: 'view-head-text' }, h('h1', { class: 'view-title' }, 'Applications'), subtitle),
    h('div', { class: 'view-head-actions' }, refreshBtn));

  // ----- Accès complet au disque -----
  const fdaSlot = h('div');
  function renderFda() {
    if (state.diskAccess) { fdaSlot.replaceChildren(); return; }
    const recheck = button('Vérifier à nouveau', {
      onClick: async () => {
        recheck.disabled = true;
        state.diskAccess = await api.diskAccess().catch(() => false);
        recheck.disabled = false;
        if (state.diskAccess) { toast('Accès complet au disque accordé.', 'green'); renderFda(); loadApps(); }
        else toast("L'accès n'est pas encore accordé.", 'orange');
      },
    });
    fdaSlot.replaceChildren(h('aside', { class: 'card-fda', 'aria-labelledby': 'fda-title' },
      h('span', { class: 'card-fda-icon' }, svgIcon('shield', 20)),
      h('div', { class: 'card-fda-body' },
        h('h2', { class: 'card-fda-title', id: 'fda-title' }, 'Autorisez l’accès complet au disque'),
        h('p', null, 'Sans lui, macOS cache une partie des fichiers laissés par vos apps et les restes trouvés seront incomplets.'),
        h('p', { class: 'card-fda-steps' }, 'Réglages › Confidentialité et sécurité › Accès complet au disque, puis activez Comète.'),
        h('div', { class: 'card-fda-actions' },
          button('Ouvrir les Réglages', { variant: 'primary', onClick: () => api.openDiskAccessSettings() }), recheck))));
  }
  renderFda();

  // ----- Barre d'outils -----
  const search = h('input', { type: 'search', class: 'search-input', placeholder: 'Rechercher une app', 'aria-label': 'Rechercher une app',
    value: state.query, id: 'app-search', autocomplete: 'off', spellcheck: false });
  search.addEventListener('input', () => { state.query = search.value; renderList(); });
  search.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') { e.preventDefault(); focusRow(0); }
    if (e.key === 'Escape' && search.value) { search.value = ''; state.query = ''; renderList(); }
  });

  const sortSel = h('select', { class: 'select', 'aria-label': 'Trier par', title: 'Trier par' },
    SORTS.map((s) => h('option', { value: s.id, selected: s.id === state.sort }, s.label)));
  const syncSortTitle = () => { sortSel.title = `Trier : ${SORTS.find((x) => x.id === state.sort)?.label}`; };
  syncSortTitle();
  sortSel.addEventListener('change', () => { state.sort = sortSel.value; syncSortTitle(); renderList(); });

  const seg = h('div', { class: 'segmented', role: 'radiogroup', 'aria-label': 'Source' });
  for (const f of SOURCE_FILTERS) {
    const b = h('button', { type: 'button', class: 'seg-btn', role: 'radio', 'aria-checked': String(state.source === f.id), dataset: { id: f.id } }, f.label);
    b.addEventListener('click', () => { state.source = f.id; syncSeg(); renderList(); });
    seg.append(b);
  }
  seg.addEventListener('keydown', (e) => {
    if (!['ArrowLeft', 'ArrowRight'].includes(e.key)) return;
    const ids = SOURCE_FILTERS.map((f) => f.id);
    const i = (ids.indexOf(state.source) + (e.key === 'ArrowRight' ? 1 : ids.length - 1)) % ids.length;
    state.source = ids[i]; syncSeg(); renderList();
    seg.querySelector(`[data-id="${ids[i]}"]`).focus();
  });
  function syncSeg() {
    for (const b of seg.children) {
      const on = b.dataset.id === state.source;
      b.setAttribute('aria-checked', String(on));
      b.tabIndex = on ? 0 : -1;
    }
  }
  syncSeg();

  const toolbar = h('div', { class: 'toolbar' },
    h('div', { class: 'toolbar-row' },
      h('label', { class: 'search' }, svgIcon('search', 14), search, h('kbd', { class: 'kbd', 'aria-hidden': 'true' }, '⌘F')),
      h('label', { class: 'select-wrap' }, svgIcon('sort', 13), sortSel)),
    h('div', { class: 'toolbar-row' }, seg));

  // ----- Liste -----
  const list = h('div', { class: 'app-list', role: 'listbox', 'aria-label': 'Applications', 'aria-multiselectable': 'true' });
  const empty = h('div', { class: 'empty', hidden: true });
  const scroller = h('div', { class: 'scroll' }, fdaSlot, list, empty);

  let visible = [];
  function renderList() {
    const q = fold(state.query.trim());
    const filter = SOURCE_FILTERS.find((f) => f.id === state.source) || SOURCE_FILTERS[0];
    visible = sortApps(state.apps.filter((a) => filter.test(a) && (!q || fold(a.name).includes(q) || fold(a.bundleId || '').includes(q))), state.sort);
    const total = state.apps.reduce((s, a) => s + a.size, 0);
    subtitle.textContent = state.appsLoaded ? `${formatCount(state.apps.length, 'app')}, ${formatSize(total)} au total` : 'Recherche des apps…';

    if (!state.appsLoaded) {
      list.replaceChildren(...Array.from({ length: 8 }, () => h('div', { class: 'app-row is-skeleton', 'aria-hidden': 'true' },
        h('span', { class: 'sk sk-cb' }), h('span', { class: 'sk sk-icon' }), h('span', { class: 'sk sk-line' }))));
      empty.hidden = true;
      return;
    }
    list.replaceChildren(...visible.map(row));
    empty.hidden = visible.length > 0;
    if (!visible.length) {
      empty.replaceChildren(
        h('p', { class: 'empty-title' }, state.query ? `Aucune app ne correspond à « ${state.query} »` : 'Aucune app dans cette catégorie'),
        h('p', { class: 'empty-sub' }, state.query ? 'Vérifiez l’orthographe ou changez de filtre.' : 'Changez de filtre ou activez d’autres sources dans les Réglages.'));
    }
    const first = list.querySelector('.is-current') || list.firstElementChild;
    if (first) first.tabIndex = 0;
    renderFooter();
  }

  function row(app) {
    const checked = state.selected.has(app.path);
    const cb = checkbox({ checked, label: `Sélectionner ${app.name}`, tabIndex: -1, onChange: (v) => toggle(app, v) });
    const used = relativeDate(app.lastUsed);
    const r = h('div', { class: 'app-row' + (checked ? ' is-checked' : '') + (app.path === currentPath ? ' is-current' : ''),
      role: 'option', 'aria-selected': String(checked), tabIndex: -1, dataset: { path: app.path } },
      cb,
      appIcon(app, 32),
      h('span', { class: 'app-text' },
        h('span', { class: 'app-name' }, app.name),
        h('span', { class: 'app-meta' },
          state.settings?.showVersion && app.version && h('span', { class: 'app-version' }, app.version),
          pill(SOURCE_LABELS[app.source] || 'Autre', SOURCE_TONE[app.source]),
          used && h('span', { class: 'app-used', title: 'Dernière ouverture' }, `ouverte ${used}`))),
      h('span', { class: 'app-size num' }, formatSize(app.size)));
    r.addEventListener('click', (e) => { if (e.target.closest('input')) return; open(app); });
    return r;
  }

  function toggle(app, v) {
    if (v) state.selected.add(app.path); else state.selected.delete(app.path);
    const r = list.querySelector(`[data-path="${CSS.escape(app.path)}"]`);
    if (r) { r.classList.toggle('is-checked', v); r.setAttribute('aria-selected', String(v)); setCheck(r.querySelector('.cb'), v); }
    renderFooter();
  }

  function open(app) { location.hash = appRoute(app.path); }

  function focusRow(i) {
    const rows = [...list.querySelectorAll('.app-row:not(.is-skeleton)')];
    if (!rows.length) return;
    const target = rows[Math.max(0, Math.min(rows.length - 1, i))];
    rows.forEach((r) => (r.tabIndex = -1));
    target.tabIndex = 0;
    target.focus();
    target.scrollIntoView({ block: 'nearest' });
  }

  list.addEventListener('keydown', (e) => {
    const rows = [...list.querySelectorAll('.app-row:not(.is-skeleton)')];
    const i = rows.indexOf(document.activeElement);
    if (i === -1) return;
    const app = visible[i];
    if (e.key === 'ArrowDown') { e.preventDefault(); focusRow(i + 1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); i === 0 ? search.focus() : focusRow(i - 1); }
    else if (e.key === 'Home') { e.preventDefault(); focusRow(0); }
    else if (e.key === 'End') { e.preventDefault(); focusRow(rows.length - 1); }
    else if (e.key === ' ') { e.preventDefault(); toggle(app, !state.selected.has(app.path)); }
    else if (e.key === 'Enter') { e.preventDefault(); open(app); }
    else if (e.key === 'a' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      const all = visible.every((a) => state.selected.has(a.path));
      visible.forEach((a) => toggle(a, !all));
    }
  });

  // ----- Pied : sélection ou zone de dépôt -----
  const footer = h('footer', { class: 'list-foot' });
  function renderFooter() {
    const sel = state.apps.filter((a) => state.selected.has(a.path));
    if (!sel.length) {
      footer.replaceChildren(h('div', { class: 'dropzone', id: 'dropzone' }, svgIcon('drop', 15),
        h('span', null, 'Glissez une app ici pour la désinstaller')));
      return;
    }
    footer.replaceChildren(
      h('div', { class: 'foot-summary' },
        h('strong', null, formatCount(sel.length, 'app cochée', 'apps cochées')),
        h('span', { class: 'num', title: 'Taille des apps, sans leurs restes' }, formatSize(sel.reduce((s, a) => s + a.size, 0)))),
      h('div', { class: 'foot-actions' },
        button('Désélectionner', { size: 'sm', onClick: () => { state.selected.clear(); renderList(); } }),
        button(sel.length > 1 ? `Désinstaller ${sel.length} apps` : 'Désinstaller', {
          variant: 'primary', size: 'sm',
          onClick: async () => {
            const res = await uninstallMany(sel);
            if (res) { state.selected.clear(); await loadApps(); }
          },
        })));
  }

  const listPane = h('section', { class: 'pane pane--list', 'aria-label': 'Liste des applications' }, header, toolbar, scroller, footer);
  const detailPane = split ? h('section', { class: 'pane pane--detail', 'aria-label': 'Détail de l’app' }) : null;
  el.replaceChildren(split ? h('div', { class: 'split' }, listPane, detailPane) : listPane);

  function showDetail(path) {
    detail?.destroy?.();
    detail = null;
    currentPath = path;
    for (const r of list.querySelectorAll('.app-row')) {
      const on = r.dataset.path === path;
      r.classList.toggle('is-current', on);
      if (on) r.scrollIntoView({ block: 'nearest' });
    }
    if (!detailPane) return;
    if (!path) {
      detailPane.replaceChildren(h('div', { class: 'detail-empty' },
        h('span', { class: 'detail-empty-mark', 'aria-hidden': 'true' }),
        h('p', { class: 'detail-empty-title' }, 'Choisissez une app'),
        h('p', { class: 'detail-empty-sub' }, 'Comète affichera la place qu’elle occupe et tous les fichiers qu’elle a laissés sur votre Mac.')));
      return;
    }
    detail = mountDetail(detailPane, path, { embedded: true });
  }

  const offs = [on('apps-loaded', renderList), on('disk-access', renderFda)];
  renderList();
  if (split) showDetail(currentPath);

  return {
    update(p) { if (split) showDetail(p.path || null); },
    focusSearch() { search.focus(); search.select(); },
    destroy() { offs.forEach((f) => f()); detail?.destroy?.(); },
  };
}
