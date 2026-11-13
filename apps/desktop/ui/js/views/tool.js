// Outil générique du ToolKit : analyse, résultats groupés, sélection rapide, nettoyage.

import { api } from '../api.js';
import { state, emit, on } from '../store.js';
import { toolById, CATEGORY_LABELS, PERIODS } from '../tools.js';
import { formatSize, formatCount } from '../format.js';
import { h, fill, button, spinner, svgIcon, openSheet, toast } from '../ui.js';
import { icon } from '../icons.js';
import { checklist, groupBy } from '../components/checklist.js';
import { confirmRemoval, resultView } from '../flows.js';

export async function scan(toolId) {
  const t = (state.tools[toolId] = { items: state.tools[toolId]?.items || [], status: 'scanning' });
  emit('tools-changed', toolId);
  try {
    t.items = await api.scanTool(toolId);
    t.status = 'done';
  } catch (err) {
    t.status = 'error';
    t.error = String(err);
  }
  emit('tools-changed', toolId);
}

export function mountTool(el, { tool: toolId }) {
  const tool = toolById(toolId);
  if (!tool) { location.hash = '#/apps'; return {}; }
  const isApps = toolId === 'unusedApps';
  const isLarge = toolId === 'unwantedFiles';
  const filters = { category: 'all', period: 'all' };

  const scanBtn = button('Analyser', { variant: 'primary', iconName: 'search', onClick: () => scan(toolId), attrs: { 'data-action': 'scan' } });
  const header = h('header', { class: 'view-head tool-head', 'data-tauri-drag-region': '' },
    h('span', { class: 'tool-glyph', html: icon(toolId, 20), 'aria-hidden': 'true' }),
    h('div', { class: 'view-head-text' },
      h('h1', { class: 'view-title' }, tool.title),
      h('p', { class: 'view-sub' }, tool.desc(state.settings))),
    h('div', { class: 'view-head-actions' }, scanBtn));

  const body = h('div', { class: 'scroll tool-body' });
  const foot = h('footer', { class: 'detail-foot tool-foot', hidden: true });
  el.replaceChildren(h('section', { class: 'pane pane--full' }, header, body, foot));

  const off = on('tools-changed', (id) => { if (id === toolId) render(); });

  function visibleItems(items) {
    const now = Date.now() / 1000;
    return items.filter((i) => {
      if (isLarge && filters.category !== 'all' && (i.category || 'other') !== filters.category) return false;
      if (isLarge && filters.period !== 'all') {
        const age = i.modified ? (now - i.modified) / 86400 : Infinity;
        if (!PERIODS.find((p) => p.id === filters.period).test(age)) return false;
      }
      return true;
    });
  }

  function render() {
    const t = state.tools[toolId];
    const status = t?.status || 'idle';
    scanBtn.disabled = status === 'scanning';
    scanBtn.querySelector('span:last-child').textContent = status === 'done' ? 'Analyser à nouveau' : 'Analyser';
    scanBtn.className = `btn btn--${status === 'done' ? 'secondary' : 'primary'}`;

    if (status === 'idle') {
      foot.hidden = true;
      body.replaceChildren(h('div', { class: 'empty empty--tool' },
        h('span', { class: 'empty-glyph', html: icon(toolId, 28), 'aria-hidden': 'true' }),
        h('p', { class: 'empty-title' }, 'Pas encore analysé'),
        h('p', { class: 'empty-sub' }, 'Lancez l’analyse : rien n’est supprimé sans votre confirmation.')));
      return;
    }
    if (status === 'scanning') {
      foot.hidden = true;
      body.replaceChildren(h('div', { class: 'scanning', 'aria-busy': 'true' }, spinner('Analyse en cours'), h('span', null, 'Analyse en cours…')));
      return;
    }
    if (status === 'error') {
      foot.hidden = true;
      body.replaceChildren(h('div', { class: 'empty' }, h('p', { class: 'empty-title' }, "L'analyse a échoué"),
        h('p', { class: 'empty-sub' }, t.error), button('Réessayer', { onClick: () => scan(toolId) })));
      return;
    }
    if (!t.items.length) {
      foot.hidden = true;
      body.replaceChildren(h('div', { class: 'empty empty--tool' },
        h('span', { class: 'empty-glyph is-ok', html: icon('check', 28), 'aria-hidden': 'true' }),
        h('p', { class: 'empty-title' }, tool.empty)));
      return;
    }
    renderResults(t);
  }

  function renderResults(t) {
    const items = visibleItems(t.items);
    const groups = groupBy(items, (i) => i.group, (g) => g, []);
    const total = t.items.reduce((s, i) => s + i.size, 0);

    const summary = h('p', { class: 'tool-summary' },
      h('span', { class: 'tool-summary-size num' }, formatSize(total)),
      h('span', null, ` trouvés dans ${formatCount(t.items.length, 'élément')}`));

    const chips = !isApps && h('div', { class: 'chips', role: 'group', 'aria-label': 'Sélection rapide' },
      h('span', { class: 'chips-label' }, 'Sélection rapide'),
      chip('Tout', () => { items.forEach((i) => (i.selected = true)); refresh(); }),
      chip('Rien', () => { items.forEach((i) => (i.selected = false)); refresh(); }),
      !isLarge && groups.length > 1 && groups.map((g) => chip(g.label, () => {
        const all = g.items.every((i) => i.selected);
        g.items.forEach((i) => (i.selected = !all)); refresh();
      }, g.items.every((i) => i.selected))));

    const filterBar = isLarge && h('div', { class: 'filters' },
      h('div', { class: 'chips', role: 'radiogroup', 'aria-label': 'Catégorie' },
        h('span', { class: 'chips-label' }, 'Catégorie'),
        [['all', 'Toutes'], ...Object.entries(CATEGORY_LABELS)]
          .filter(([id]) => id === 'all' || t.items.some((i) => (i.category || 'other') === id))
          .map(([id, label]) => radioChip(label, filters.category === id, () => { filters.category = id; render(); }))),
      h('label', { class: 'select-wrap' }, h('span', { class: 'sr-only' }, 'Période'),
        (() => {
          const s = h('select', { class: 'select', 'aria-label': 'Période de modification' },
            PERIODS.map((p) => h('option', { value: p.id, selected: p.id === filters.period }, p.label)));
          s.addEventListener('change', () => { filters.period = s.value; render(); });
          return s;
        })()));

    const list = items.length ? checklist(groups, {
      onChange: updateFoot,
      showChecks: !isApps,
      showDates: isLarge || isApps || toolId === 'screenshots' || toolId === 'installationFiles',
      rowAction: isApps ? (item) => button('Désinstaller…', { size: 'sm', onClick: (e) => { e.stopPropagation(); location.hash = '#/apps/' + encodeURIComponent(item.path); } }) : null,
    }) : null;

    fill(body, summary, filterBar, chips,
      list ? list.el : h('div', { class: 'empty empty--inline' }, h('p', { class: 'empty-title' }, 'Aucun fichier avec ces filtres')));

    function refresh() { list?.sync(); updateFoot(); syncChips(); }
    function syncChips() {
      if (!chips) return;
      const groupChips = [...chips.querySelectorAll('.chip')].slice(2);
      groupChips.forEach((c, i) => c.setAttribute('aria-pressed', String(groups[i].items.every((x) => x.selected))));
    }

    function updateFoot() {
      if (isApps) { foot.hidden = true; return; }
      const sel = items.filter((i) => i.selected);
      const size = sel.reduce((s, i) => s + i.size, 0);
      foot.hidden = false;
      foot.replaceChildren(
        h('span', { class: 'foot-summary' }, h('strong', null, formatCount(sel.length, 'élément coché', 'éléments cochés')), h('span', { class: 'num' }, formatSize(size))),
        button('Nettoyer', { variant: 'primary', iconName: 'sparkle', attrs: { disabled: sel.length === 0, 'data-action': 'clean' }, onClick: () => clean(sel, size) }));
      syncChips();
    }
    updateFoot();
  }

  async function clean(sel, size) {
    const mode = await confirmRemoval({
      title: `Nettoyer ${tool.title.toLowerCase()} ?`,
      lead: `${formatCount(sel.length, 'élément coché sera supprimé', 'éléments cochés seront supprimés')}.`,
      total: size, count: sel.length, actionLabel: 'Nettoyer',
    });
    if (!mode) return;
    let report;
    try { report = await api.removeItems(tool.title, sel.map((i) => i.path), mode); }
    catch (err) { toast(`Le nettoyage a échoué : ${err}`, 'red'); return; }
    const t = state.tools[toolId];
    const removed = new Set(report.removed);
    t.items = t.items.filter((i) => !removed.has(i.path));
    emit('tools-changed', toolId);
    await openSheet((close) => h('div', { class: 'sheet-body' }, resultView({
      title: `${tool.title} : nettoyage terminé`, report, compact: true, onDone: () => close(true),
    })), { label: 'Résultat du nettoyage' });
  }

  function chip(label, onClick, pressed) {
    return h('button', { type: 'button', class: 'chip', onClick, 'aria-pressed': pressed == null ? null : String(pressed) }, label);
  }
  function radioChip(label, checked, onClick) {
    return h('button', { type: 'button', class: 'chip', role: 'radio', 'aria-checked': String(checked), onClick }, label);
  }

  render();
  return { destroy() { off(); } };
}
