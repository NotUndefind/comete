// Détail d'une app : restes groupés, app ouverte, désinstallation et résultat.

import { api } from '../api.js';
import { state, emit } from '../store.js';
import { KIND_LABELS, KIND_ORDER } from '../tools.js';
import { formatSize, formatCount, basename } from '../format.js';
import { h, button, appIcon, spinner, svgIcon, pill, toast } from '../ui.js';
import { checklist, groupBy } from '../components/checklist.js';
import { confirmRemoval, resultView, progressView, atLeast } from '../flows.js';

export const isTrashed = (path) => /\/\.Trash\//.test(path);

async function resolveApp(path) {
  const known = state.apps.find((a) => a.path === path);
  if (known) return known;
  try { return await api.inspectApp(path); }
  catch { return { name: basename(path).replace(/\.app$/, ''), bundleId: null, version: null, path, iconPath: null, size: 0, source: 'other', lastUsed: null }; }
}

/** Monte le détail dans `el`. embedded = affiché dans la vue partagée. */
export function mountDetail(el, path, { embedded = false } = {}) {
  let alive = true;
  const trashed = isTrashed(path);
  el.replaceChildren(h('div', { class: 'detail is-loading', 'aria-busy': 'true' },
    h('div', { class: 'detail-loading' }, spinner('Recherche des fichiers restants'), h('span', null, 'Recherche des fichiers restants…'))));

  (async () => {
    const app = await resolveApp(path);
    const [leftovers, pids] = await Promise.all([
      api.findLeftovers(path).catch(() => []),
      api.runningPids(path).catch(() => []),
    ]);
    if (!alive) return;
    render(app, leftovers, pids);
  })();

  function render(app, leftovers, pids) {
    const appSize = trashed ? 0 : app.size;
    const totalEl = h('span', { class: 'detail-total-value num' });
    const breakdownEl = h('span', { class: 'detail-total-break' });
    const footSummary = h('span', { class: 'foot-summary' });
    const runningSlot = h('div');

    const back = !embedded && h('a', { class: 'back-link', href: '#/apps' }, svgIcon('chevron', 12), 'Applications');

    const header = h('header', { class: 'detail-head', 'data-tauri-drag-region': '' },
      appIcon(app, 64),
      h('div', { class: 'detail-id' },
        h('h1', { class: 'detail-name' }, app.name),
        h('p', { class: 'detail-bundle' },
          app.bundleId && h('span', null, app.bundleId),
          state.settings?.showVersion && app.version && h('span', null, `version ${app.version}`))),
      h('div', { class: 'detail-total' }, totalEl, breakdownEl));

    const groups = groupBy(leftovers, (l) => l.kind, (k) => KIND_LABELS[k] || KIND_LABELS.other, KIND_ORDER);
    const list = leftovers.length
      ? checklist(groups, { onChange: update })
      : null;

    const action = button(trashed ? 'Supprimer les restes' : 'Désinstaller', { variant: 'primary', iconName: 'trash', onClick: confirm,
      attrs: { 'data-action': 'uninstall' } });

    const body = h('div', { class: 'detail-body' },
      trashed && h('div', { class: 'banner banner--info', role: 'note' }, svgIcon('trash', 16),
        h('div', { class: 'banner-text' },
          h('strong', null, 'Cette app est dans la corbeille.'),
          h('span', null, 'Ses fichiers restants sont toujours sur votre Mac. Cochez ceux à supprimer.'))),
      runningSlot,
      list ? list.el : h('div', { class: 'empty empty--inline' },
        h('p', { class: 'empty-title' }, 'Aucun fichier restant'),
        h('p', { class: 'empty-sub' }, trashed ? 'Cette app n’a rien laissé derrière elle.' : 'Seule l’app elle-même sera supprimée.')));

    const foot = h('footer', { class: 'detail-foot' }, footSummary, action);

    const root = h('div', { class: `detail${embedded ? ' detail--embedded' : ''}` },
      back && h('div', { class: 'detail-nav', 'data-tauri-drag-region': '' }, back),
      h('div', { class: 'scroll' }, header, body), foot);
    el.replaceChildren(root);

    function renderRunning() {
      if (!pids.length || trashed) { runningSlot.replaceChildren(); return; }
      const quit = button("Quitter l'app", { size: 'sm', iconName: 'power', onClick: async () => {
        quit.disabled = true; quit.append(spinner());
        const ok = await api.quitApp(app.path, app.bundleId).catch(() => false);
        pids = ok ? await api.runningPids(app.path).catch(() => []) : pids;
        if (pids.length) { toast(`${app.name} ne s’est pas fermée. Quittez-la manuellement.`, 'orange'); quit.disabled = false; quit.querySelector('.spinner')?.remove(); }
        renderRunning(); update();
      } });
      runningSlot.replaceChildren(h('div', { class: 'banner banner--warn', role: 'status' }, svgIcon('warning', 16),
        h('div', { class: 'banner-text' },
          h('strong', null, "L'app est ouverte."),
          h('span', null, 'Quittez-la avant de la désinstaller pour que tous ses fichiers puissent être supprimés.')),
        quit));
    }

    function selected() { return leftovers.filter((l) => l.selected); }
    function update() {
      const sel = selected();
      const restes = sel.reduce((s, l) => s + l.size, 0);
      totalEl.textContent = formatSize(appSize + restes);
      breakdownEl.textContent = trashed
        ? `${formatCount(sel.length, 'reste coché', 'restes cochés')}`
        : `App ${formatSize(app.size)} + restes ${formatSize(restes)}`;
      footSummary.replaceChildren(
        h('strong', null, trashed ? formatCount(sel.length, 'élément', 'éléments') : `L'app et ${formatCount(sel.length, 'reste', 'restes')}`),
        h('span', { class: 'num' }, formatSize(appSize + restes)));
      const blocked = pids.length > 0 && !trashed;
      action.disabled = blocked || (trashed && sel.length === 0);
      action.title = blocked ? "Quittez l'app pour la désinstaller" : '';
    }

    async function confirm() {
      const sel = selected();
      const total = appSize + sel.reduce((s, l) => s + l.size, 0);
      const mode = await confirmRemoval({
        title: trashed ? `Supprimer les restes de ${app.name} ?` : `Désinstaller ${app.name} ?`,
        lead: trashed ? 'Les fichiers cochés seront supprimés.' : "L'app et les fichiers restants cochés seront supprimés.",
        total, count: sel.length + (trashed ? 0 : 1),
        actionLabel: trashed ? 'Supprimer les restes' : 'Désinstaller',
      });
      if (!mode) return;
      const prog = progressView({
        title: trashed ? `Suppression des restes de ${app.name}` : `Désinstallation de ${app.name}`,
        count: sel.length + (trashed ? 0 : 1), size: total,
      });
      el.replaceChildren(h('div', { class: 'detail detail--progress' }, prog.el));
      await prog.ready;
      let report;
      try {
        report = await atLeast(() => (trashed
          ? api.removeItems(app.name, sel.map((l) => l.path), mode)
          : api.uninstall({ appPath: app.path, name: app.name, bundleId: app.bundleId, leftovers: sel.map((l) => l.path), mode })));
      } catch (err) {
        report = { removed: [], failed: [{ path: app.path, reason: String(err), needsAdmin: false }], freed: 0 };
      }
      prog.stop();
      if (!alive) return;
      emit('apps-changed');
      el.replaceChildren(h('div', { class: 'detail detail--result' }, h('div', { class: 'scroll' }, resultView({
        title: trashed ? `Les restes de ${app.name} sont supprimés` : `${app.name} est désinstallée`,
        report,
        doneLabel: 'Retour aux applications',
        onDone: () => { location.hash = '#/apps'; },
      }))));
      el.querySelector('.result-actions .btn')?.focus();
    }

    renderRunning();
    update();
  }

  return { destroy() { alive = false; } };
}
