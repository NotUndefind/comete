// Historique des suppressions, groupé par jour.

import { api } from '../api.js';
import { formatSize, formatCount, dayLabel, timeOfDay, relativeDate } from '../format.js';
import { h, button, pill, spinner, svgIcon, openSheet, toast } from '../ui.js';

export function mountHistory(el) {
  let alive = true;
  const clearBtn = button('Vider l’historique', { onClick: clear, attrs: { disabled: true } });
  const sub = h('p', { class: 'view-sub' }, 'Tout ce que Comète a supprimé pour vous.');
  const body = h('div', { class: 'scroll history-body' }, h('div', { class: 'scanning' }, spinner(), h('span', null, 'Chargement…')));
  el.replaceChildren(h('section', { class: 'pane pane--full' },
    h('header', { class: 'view-head', 'data-tauri-drag-region': '' },
      h('div', { class: 'view-head-text' }, h('h1', { class: 'view-title' }, 'Historique'), sub),
      h('div', { class: 'view-head-actions' }, clearBtn)),
    body));

  async function load() {
    const entries = await api.history().catch(() => []);
    if (!alive) return;
    entries.sort((a, b) => b.date - a.date);
    clearBtn.disabled = entries.length === 0;
    if (!entries.length) {
      body.replaceChildren(h('div', { class: 'empty empty--tool' },
        h('span', { class: 'empty-glyph', html: svgIcon('history', 28).innerHTML, 'aria-hidden': 'true' }),
        h('p', { class: 'empty-title' }, 'Aucune suppression pour l’instant'),
        h('p', { class: 'empty-sub' }, 'Chaque désinstallation et chaque nettoyage apparaîtra ici.')));
      return;
    }
    const freed = entries.reduce((s, e) => s + e.freed, 0);
    const days = new Map();
    for (const e of entries) {
      const k = dayLabel(e.date);
      if (!days.has(k)) days.set(k, []);
      days.get(k).push(e);
    }
    body.replaceChildren(
      h('p', { class: 'history-total' }, 'Comète a libéré ', h('span', { class: 'num' }, formatSize(freed)), ` en ${formatCount(entries.length, 'opération')}.`),
      ...[...days].map(([label, list]) => h('section', { class: 'history-day', 'aria-label': label },
        h('h2', { class: 'history-day-title' }, label),
        h('ul', { class: 'history-list', role: 'list' }, list.map((e) => h('li', { class: 'history-row' },
          h('span', { class: `history-mark ${e.mode === 'permanent' ? 'is-perm' : ''}`, 'aria-hidden': 'true' }, svgIcon(e.mode === 'permanent' ? 'close' : 'trash', 14)),
          h('span', { class: 'history-text' },
            h('span', { class: 'history-title' }, e.title),
            h('span', { class: 'history-meta' },
              h('time', { datetime: new Date(e.date * 1000).toISOString(), title: relativeDate(e.date) }, timeOfDay(e.date)),
              h('span', null, formatCount(e.paths.length, 'élément')))),
          e.mode === 'permanent' ? pill('Définitif', 'red') : pill('Corbeille', 'neutral'),
          h('span', { class: 'history-freed num' }, `+${formatSize(e.freed)}`))))))
    );
  }

  async function clear() {
    const ok = await openSheet((close) => h('div', { class: 'sheet-body' },
      h('h2', { class: 'sheet-title' }, 'Vider l’historique ?'),
      h('p', { class: 'sheet-lead' }, 'La liste sera effacée. Les fichiers déjà supprimés ne sont pas concernés.'),
      h('div', { class: 'sheet-actions' }, button('Annuler', { onClick: () => close(false) }),
        button('Vider', { variant: 'danger', onClick: () => close(true) }))), { label: 'Vider l’historique' });
    if (!ok) return;
    await api.clearHistory();
    toast('Historique vidé.');
    load();
  }

  load();
  return { destroy() { alive = false; } };
}
