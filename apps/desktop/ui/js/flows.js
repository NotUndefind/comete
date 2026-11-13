// Flux partagés : confirmation de suppression, écran de résultat, désinstallation en série.

import { api, listen } from './api.js';
import { state, emit } from './store.js';
import { formatSize, formatCount, splitPath } from './format.js';
import { h, fill, button, openSheet, modeChooser, spinner, appIcon, svgIcon } from './ui.js';

/** Feuille de confirmation. Résout avec le mode choisi, ou null si annulé. */
export function confirmRemoval({ title, lead, total, count, actionLabel = 'Supprimer', details }) {
  return openSheet((close) => {
    const chooser = modeChooser(state.settings?.removeMode || 'trash', (m) => sync(m));
    const go = button(actionLabel, { variant: 'primary', onClick: () => close(chooser.get()) });
    const sync = (m) => { go.className = `btn btn--${m === 'permanent' ? 'danger' : 'primary'}`; };
    sync(chooser.get());
    return h('div', { class: 'sheet-body' },
      h('h2', { class: 'sheet-title' }, title),
      lead && h('p', { class: 'sheet-lead' }, lead),
      details,
      h('div', { class: 'sheet-total' },
        h('span', null, formatCount(count, 'élément')),
        h('strong', { class: 'num' }, formatSize(total))),
      chooser.el,
      h('div', { class: 'sheet-actions' },
        button('Annuler', { onClick: () => close(null) }), go));
  }, { label: title });
}

/**
 * Écran « suppression en cours » : étoile animée, barre qui suit l'événement
 * `remove-progress`. Attendre `ready` avant de lancer la suppression pour ne rien rater.
 */
export function progressView({ title, count, size }) {
  const fillEl = h('span');
  const bar = h('div', { class: 'progress-bar is-indeterminate', role: 'progressbar',
    'aria-label': title, 'aria-valuemin': '0', 'aria-valuemax': String(count || 0), 'aria-valuenow': '0' }, fillEl);
  const counter = h('span', { class: 'num' }, count ? `0 sur ${count}` : '');
  const el = h('div', { class: 'removing', 'aria-busy': 'true' },
    h('span', { class: 'removing-mark', 'aria-hidden': 'true' }, h('span', { class: 'removing-star' })),
    h('h2', { class: 'removing-title' }, title),
    h('p', { class: 'removing-sub' }, size ? h('span', { class: 'num' }, formatSize(size)) : null, size && count ? ' · ' : null, counter),
    bar,
    h('p', { class: 'removing-hint' }, 'Ne quittez pas Comète pendant la suppression.'));
  let unlisten = null;
  const ready = listen('remove-progress', ({ payload }) => {
    const { done = 0, total = count } = payload || {};
    if (!total) return;
    bar.classList.toggle('is-indeterminate', done === 0);
    fillEl.style.width = `${Math.round((done / total) * 100)}%`;
    bar.setAttribute('aria-valuemax', String(total));
    bar.setAttribute('aria-valuenow', String(done));
    counter.textContent = `${done} sur ${total}`;
  }).then((u) => { unlisten = u; }).catch(() => {});
  return { el, ready, stop: () => { try { unlisten?.(); } catch { /* déjà arrêté */ } } };
}

/** Exécute `task` en garantissant une durée minimale (évite un écran de progression qui clignote). */
export async function atLeast(task, ms = 700) {
  const [r] = await Promise.all([task(), new Promise((res) => setTimeout(res, ms))]);
  return r;
}

/** Ouvre une feuille verrouillée avec la progression, exécute `task`, puis affiche le résultat dans la même feuille. */
export function removeWithProgress({ title, count, size, task, resultTitle }) {
  return openSheet((close, dlg) => {
    dlg.dataset.locked = '1';
    const body = h('div', { class: 'sheet-body sheet-body--progress' });
    const prog = progressView({ title, count, size });
    body.append(prog.el);
    (async () => {
      await prog.ready;
      let report;
      try { report = await atLeast(task); }
      catch (err) { report = { removed: [], failed: [{ path: '', reason: String(err), needsAdmin: false }], freed: 0 }; }
      prog.stop();
      delete dlg.dataset.locked;
      body.classList.remove('sheet-body--progress');
      body.replaceChildren(resultView({ title: resultTitle(report), report, compact: true, onDone: () => close(report) }));
      body.querySelector('.result-actions .btn')?.focus();
    })();
    return body;
  }, { label: title });
}

/** Contenu de l'écran de résultat (succès + échecs éventuels). */
export function resultView({ title, report, onDone, doneLabel = 'Terminé', compact = false }) {
  const root = h('div', { class: `result${compact ? ' result--compact' : ''}` });
  const render = (rep) => {
    const adminFails = rep.failed.filter((f) => f.needsAdmin);
    const otherFails = rep.failed.filter((f) => !f.needsAdmin);
    const ok = rep.removed.length > 0 || rep.failed.length === 0;
    fill(root,
      h('div', { class: `result-mark ${ok ? 'is-ok' : 'is-warn'}`, 'aria-hidden': 'true' }, svgIcon(ok ? 'check' : 'warning', 22)),
      h('h2', { class: 'result-title' }, title),
      h('p', { class: 'result-freed' }, h('span', { class: 'num' }, formatSize(rep.freed)), ' libérés'),
      h('p', { class: 'result-sub' }, formatCount(rep.removed.length, 'élément supprimé', 'éléments supprimés')),
      rep.failed.length > 0 && h('div', { class: 'result-fails', role: 'alert' },
        h('p', { class: 'result-fails-title' },
          adminFails.length
            ? `${formatCount(adminFails.length, 'élément demande', 'éléments demandent')} le mot de passe administrateur.`
            : `${formatCount(otherFails.length, 'élément n’a pas pu', 'éléments n’ont pas pu')} être supprimé${otherFails.length > 1 ? 's' : ''}.`),
        h('ul', { class: 'result-fails-list' }, rep.failed.slice(0, 6).map((f) =>
          h('li', null, h('span', { class: 'fail-path', title: f.path }, h('strong', null, splitPath(f.path).name), ' ', splitPath(f.path).dir), h('span', { class: 'fail-reason' }, f.reason)))),
        rep.failed.length > 6 && h('p', { class: 'result-more' }, `et ${rep.failed.length - 6} autres`),
        adminFails.length > 0 && button('Supprimer avec le mot de passe administrateur', {
          variant: 'primary', iconName: 'lock',
          onClick: async (e) => {
            const btn = e.currentTarget; btn.disabled = true; btn.append(spinner());
            try {
              const r2 = await api.removeWithAdmin(adminFails.map((f) => f.path));
              render({ removed: [...rep.removed, ...r2.removed], failed: [...otherFails, ...r2.failed], freed: rep.freed + r2.freed });
            } catch (err) { btn.disabled = false; btn.querySelector('.spinner')?.remove(); }
          },
        })),
      h('div', { class: 'result-actions' }, button(doneLabel, { variant: rep.failed.length ? 'secondary' : 'primary', onClick: onDone })));
  };
  render(report);
  return root;
}

/** Désinstalle plusieurs apps l'une après l'autre, dans une seule feuille. */
export async function uninstallMany(apps) {
  return openSheet((close, dlg) => {
    const body = h('div', { class: 'sheet-body' });
    const plans = apps.map((app) => ({ app, leftovers: null }));
    let mode = state.settings?.removeMode || 'trash';

    const listEl = h('ul', { class: 'multi-list' }, plans.map((p) => {
      p.sizeEl = h('span', { class: 'num multi-size' }, spinner('Recherche des restes'));
      return h('li', null, appIcon(p.app, 24), h('span', { class: 'multi-name' }, p.app.name), p.sizeEl);
    }));
    const totalEl = h('strong', { class: 'num' }, '…');
    const chooser = modeChooser(mode, (m) => { mode = m; go.className = `btn btn--${m === 'permanent' ? 'danger' : 'primary'}`; });
    const go = button('Désinstaller', { variant: mode === 'permanent' ? 'danger' : 'primary', attrs: { disabled: true }, onClick: run });

    body.append(
      h('h2', { class: 'sheet-title' }, `Désinstaller ${formatCount(apps.length, 'app')} ?`),
      h('p', { class: 'sheet-lead' }, 'Chaque app sera supprimée avec ses fichiers restants cochés par défaut. Les apps ouvertes seront quittées.'),
      listEl,
      h('div', { class: 'sheet-total' }, h('span', null, 'Total'), totalEl),
      chooser.el,
      h('div', { class: 'sheet-actions' }, button('Annuler', { onClick: () => close(null) }), go));

    Promise.all(plans.map(async (p) => {
      try { p.leftovers = (await api.findLeftovers(p.app.path)).filter((l) => l.selected); }
      catch { p.leftovers = []; }
      const size = p.app.size + p.leftovers.reduce((s, l) => s + l.size, 0);
      p.sizeEl.replaceChildren(formatSize(size));
      return size;
    })).then((sizes) => {
      totalEl.textContent = formatSize(sizes.reduce((a, b) => a + b, 0));
      go.disabled = false;
    });

    async function run() {
      dlg.dataset.locked = '1';
      const bar = h('div', { class: 'progress-bar' }, h('span', { style: 'width:0%' }));
      const label = h('p', { class: 'progress-label' });
      body.replaceChildren(h('div', { class: 'removing removing--multi', 'aria-busy': 'true' },
        h('span', { class: 'removing-mark', 'aria-hidden': 'true' }, h('span', { class: 'removing-star' })),
        h('h2', { class: 'removing-title' }, 'Désinstallation en cours'), label, bar));
      const total = { removed: [], failed: [], freed: 0 };
      for (const [i, p] of plans.entries()) {
        label.textContent = `${p.app.name} (${i + 1} sur ${plans.length})`;
        bar.firstChild.style.width = `${(i / plans.length) * 100}%`;
        try {
          const pids = await api.runningPids(p.app.path);
          if (pids.length) await api.quitApp(p.app.path, p.app.bundleId);
          const r = await api.uninstall({ appPath: p.app.path, name: p.app.name, bundleId: p.app.bundleId,
            leftovers: p.leftovers.map((l) => l.path), mode });
          total.removed.push(...r.removed); total.failed.push(...r.failed); total.freed += r.freed;
        } catch (err) {
          total.failed.push({ path: p.app.path, reason: String(err), needsAdmin: false });
        }
      }
      bar.firstChild.style.width = '100%';
      delete dlg.dataset.locked;
      emit('apps-changed');
      body.replaceChildren(resultView({
        title: `${formatCount(plans.length, 'app désinstallée', 'apps désinstallées')}`,
        report: total, compact: true, onDone: () => close(total),
      }));
      body.querySelector('.btn--primary')?.focus();
    }
    return body;
  }, { label: 'Désinstaller plusieurs apps' });
}
