// Point d'entrée : réglages, thème, routeur, événements Tauri, raccourcis.

import { api, listen, isMock } from './api.js';
import { state, on, emit } from './store.js';
import { toast } from './ui.js';
import { mountSidebar } from './views/sidebar.js';
import { mountApps, loadApps, appRoute } from './views/apps.js';
import { mountDetail } from './views/detail.js';
import { mountTool } from './views/tool.js';
import { mountStorage } from './views/storage.js';
import { mountHistory } from './views/history.js';
import { mountSettings } from './views/settings.js';

const root = document.documentElement;
const viewEl = document.getElementById('view');
let sidebar;
let current = { key: null, instance: null };

// ---------- Thème ----------
function applyTheme() {
  const t = state.settings?.theme;
  if (t === 'light' || t === 'dark') root.dataset.theme = t;
  else delete root.dataset.theme;
}

// ---------- Routeur ----------
function parse(hash) {
  const path = (hash || '').replace(/^#/, '') || '/apps';
  let m;
  if (path === '/apps') return { name: 'apps', path, params: {} };
  if ((m = path.match(/^\/apps\/(.+)$/))) return { name: 'detail', path, params: { path: decodeURIComponent(m[1]) } };
  if ((m = path.match(/^\/tool\/(\w+)$/))) return { name: 'tool', path, params: { tool: m[1] } };
  if (path === '/storage') return { name: 'storage', path, params: {} };
  if (path === '/history') return { name: 'history', path, params: {} };
  if (path === '/settings') return { name: 'settings', path, params: {} };
  return { name: 'apps', path: '/apps', params: {} };
}

function route() {
  const r = parse(location.hash);
  sidebar.setActive(r.path);
  const split = !!state.settings?.splitView;
  // En vue partagée, la liste et le détail sont un seul écran.
  const key = (r.name === 'detail' && split) ? 'apps' : r.name === 'tool' ? `tool:${r.params.tool}` : r.name;

  if (current.key === key && current.instance?.update) { current.instance.update(r.params); return; }
  current.instance?.destroy?.();
  viewEl.classList.remove('is-entering');
  void viewEl.offsetWidth;
  viewEl.classList.add('is-entering');

  let instance;
  switch (r.name) {
    case 'apps': instance = mountApps(viewEl, {}); break;
    case 'detail': instance = split ? mountApps(viewEl, r.params) : mountDetailView(r.params.path); break;
    case 'tool': instance = mountTool(viewEl, r.params); break;
    case 'storage': instance = mountStorage(viewEl); break;
    case 'history': instance = mountHistory(viewEl); break;
    case 'settings': instance = mountSettings(viewEl); break;
  }
  current = { key, instance };
  document.title = `Comète`;
}

function mountDetailView(path) {
  const pane = document.createElement('section');
  pane.className = 'pane pane--full';
  viewEl.replaceChildren(pane);
  return mountDetail(pane, path, { embedded: false });
}

export function openApp(path) { location.hash = appRoute(path); }

// ---------- Raccourcis ----------
document.addEventListener('keydown', (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'f') {
    e.preventDefault();
    if (!current.instance?.focusSearch) { location.hash = '#/apps'; requestAnimationFrame(() => current.instance?.focusSearch?.()); }
    else current.instance.focusSearch();
  }
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'r') {
    // Pas de rechargement de la page : on actualise la vue courante.
    e.preventDefault();
    const btn = document.querySelector('[data-refresh]');
    if (btn && !btn.disabled && !document.querySelector('dialog[open]')) btn.click();
  }
  if ((e.metaKey || e.ctrlKey) && e.key === ',') { e.preventDefault(); location.hash = '#/settings'; }
});

// ---------- Glisser-déposer d'un .app ----------
const overlay = document.getElementById('drop-overlay');
const showOverlay = (v) => { overlay.classList.toggle('is-visible', v); overlay.setAttribute('aria-hidden', String(!v)); };

async function handleDrop(paths = []) {
  showOverlay(false);
  const apps = paths.filter((p) => /\.app\/?$/.test(p));
  if (!apps.length) { if (paths.length) toast('Déposez une app (.app) pour la désinstaller.', 'orange'); return; }
  const path = apps[0].replace(/\/$/, '');
  try {
    const app = await api.inspectApp(path);
    if (!state.apps.some((a) => a.path === app.path)) state.apps.push(app);
    openApp(app.path);
  } catch (err) {
    toast(`Impossible de lire cette app : ${err}`, 'red');
  }
}

// ---------- Démarrage ----------
async function init() {
  if (isMock) root.classList.add('is-browser');
  state.settings = await api.getSettings().catch(() => ({ theme: 'system', splitView: true, showVersion: true, removeMode: 'trash', unusedDays: 90, largeFileBytes: 104857600 }));
  applyTheme();
  sidebar = mountSidebar(document.getElementById('nav'));

  on('settings-changed', applyTheme);
  on('apps-changed', () => loadApps());

  window.addEventListener('hashchange', route);
  route();

  const [fda] = await Promise.all([api.diskAccess().catch(() => true), loadApps()]);
  state.diskAccess = fda;
  if (!fda) emit('disk-access');

  // Événements Tauri
  listen('tauri://drag-enter', () => showOverlay(true));
  listen('tauri://drag-over', () => showOverlay(true));
  listen('tauri://drag-leave', () => showOverlay(false));
  listen('tauri://drag-drop', (e) => handleDrop(e.payload?.paths));
  listen('trashed-app', (e) => { if (e.payload?.path) openApp(e.payload.path); });

  const pending = await api.pendingTrashed().catch(() => []);
  if (pending.length) openApp(pending[0]);

  if (isMock) {
    // Aperçu navigateur : un survol de fichier montre la zone de dépôt.
    window.addEventListener('dragover', (e) => { e.preventDefault(); showOverlay(true); });
    window.addEventListener('dragleave', (e) => { if (!e.relatedTarget) showOverlay(false); });
    window.addEventListener('drop', (e) => { e.preventDefault(); handleDrop(['/Applications/Zoom.app']); });
    const demo = new URLSearchParams(location.search).get('demo');
    if (demo) import('./demo.js').then((m) => m.run(demo));
  }
}

init();
