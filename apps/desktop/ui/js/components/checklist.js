// Liste groupée avec cases par groupe (tri-état) et par ligne.
// Utilisée pour les restes d'une app et pour les résultats du ToolKit.

import { api } from '../api.js';
import { formatSize, formatCount, splitPath, relativeDate } from '../format.js';
import { h, checkbox, setCheck, pill, svgIcon } from '../ui.js';

/**
 * groups : [{ id, label, items: [{ path, label?, size, selected, needsAdmin?, modified? }] }]
 * options : { onChange(), rowAction?(item) → Node, showChecks = true, showDates = false }
 */
export function checklist(groups, { onChange, rowAction, showChecks = true, showDates = false } = {}) {
  const root = h('div', { class: 'checklist' });
  const groupRefs = [];

  for (const g of groups) {
    const groupState = () => {
      const n = g.items.filter((i) => i.selected).length;
      return n === 0 ? false : n === g.items.length ? true : 'mixed';
    };
    const listId = `grp-${Math.random().toString(36).slice(2, 8)}`;
    const groupSize = g.items.reduce((s, i) => s + i.size, 0);
    const rowRefs = [];

    const gcb = showChecks && checkbox({
      checked: groupState(), label: `Tout cocher : ${g.label}`,
      onChange: (v) => { g.items.forEach((i) => (i.selected = v)); sync(); onChange?.(); },
    });
    const toggle = h('button', { type: 'button', class: 'grp-toggle', 'aria-expanded': 'true', 'aria-controls': listId,
      'aria-label': `Replier ${g.label}` }, svgIcon('chevronDown', 14));
    const head = h('div', { class: 'grp-head' },
      toggle, gcb,
      h('span', { class: 'grp-title' }, g.label),
      h('span', { class: 'grp-count' }, formatCount(g.items.length, 'élément')),
      h('span', { class: 'grp-size num' }, formatSize(groupSize)));
    const list = h('ul', { class: 'grp-list', id: listId, role: 'list' });

    toggle.addEventListener('click', () => {
      const open = toggle.getAttribute('aria-expanded') !== 'true';
      toggle.setAttribute('aria-expanded', String(open));
      toggle.setAttribute('aria-label', `${open ? 'Replier' : 'Déplier'} ${g.label}`);
      list.hidden = !open;
    });

    for (const item of g.items) {
      const { name, dir } = splitPath(item.path);
      const primary = item.label && item.label !== name ? item.label : name;
      const secondary = item.label && item.label !== name ? `${dir}/${name}` : dir;
      const cb = showChecks && checkbox({
        checked: item.selected, label: primary,
        onChange: (v) => { item.selected = v; sync(); onChange?.(); },
      });
      const reveal = h('button', { type: 'button', class: 'icon-btn row-reveal', title: 'Afficher dans le Finder',
        'aria-label': `Afficher ${primary} dans le Finder`, onClick: (e) => { e.stopPropagation(); api.reveal(item.path); } },
        svgIcon('reveal', 14));
      const li = h('li', { class: 'row' + (showChecks ? ' row--check' : '') },
        cb || null,
        h('span', { class: 'row-text' },
          h('span', { class: 'row-name' }, primary),
          h('span', { class: 'row-path', title: item.path }, secondary)),
        h('span', { class: 'row-tags' },
          item.needsAdmin && pill('admin', 'red', 'lock'),
          item.kind === 'importantFiles' && pill('à vérifier', 'orange'),
          showDates && item.modified && h('span', { class: 'row-date' }, relativeDate(item.modified))),
        h('span', { class: 'row-size num' }, formatSize(item.size)),
        reveal,
        rowAction?.(item));
      if (showChecks) {
        li.addEventListener('click', (e) => {
          if (e.target.closest('button, a, input')) return;
          item.selected = !item.selected; sync(); onChange?.();
        });
      }
      rowRefs.push({ item, cb, li });
      list.append(li);
    }

    function sync() {
      if (gcb) setCheck(gcb, groupState());
      for (const r of rowRefs) {
        if (r.cb) setCheck(r.cb, r.item.selected);
        r.li.classList.toggle('is-checked', !!r.item.selected);
      }
    }
    sync();
    groupRefs.push({ g, sync });
    root.append(h('section', { class: 'grp', 'aria-label': g.label }, head, list));
  }

  return {
    el: root,
    sync: () => groupRefs.forEach((r) => r.sync()),
  };
}

/** Regroupe des éléments par clé, dans l'ordre donné (les clés inconnues vont à la fin). */
export function groupBy(items, keyOf, labelOf, order = []) {
  const map = new Map();
  for (const it of items) {
    const k = keyOf(it);
    if (!map.has(k)) map.set(k, { id: k, label: labelOf(k), items: [] });
    map.get(k).items.push(it);
  }
  const rank = (k) => { const i = order.indexOf(k); return i === -1 ? 1e3 : i; };
  return [...map.values()].sort((a, b) => rank(a.id) - rank(b.id));
}
