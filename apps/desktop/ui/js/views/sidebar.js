// Barre latérale : navigation + badges de taille du ToolKit.

import { state, on, emit, toolTotal } from '../store.js';
import { api } from '../api.js';
import { TOOLS } from '../tools.js';
import { formatSize, formatNumber } from '../format.js';
import { h } from '../ui.js';
import { icon } from '../icons.js';

function item(href, iconName, label, badgeKey) {
  return h('a', { class: 'nav-item', href, dataset: { badge: badgeKey || '' } },
    h('span', { class: 'nav-icon', html: icon(iconName) }),
    h('span', { class: 'nav-label' }, label),
    h('span', { class: 'nav-badge num', 'aria-hidden': 'true' }));
}

export function mountSidebar(nav) {
  nav.replaceChildren(
    h('div', { class: 'nav-section' },
      h('p', { class: 'nav-heading', id: 'nav-h-uninstall' }, 'Désinstaller'),
      h('div', { role: 'list', 'aria-labelledby': 'nav-h-uninstall' }, item('#/apps', 'apps', 'Applications', 'apps'))),
    h('div', { class: 'nav-section' },
      h('p', { class: 'nav-heading', id: 'nav-h-disk' }, 'Disque'),
      h('div', { role: 'list', 'aria-labelledby': 'nav-h-disk' }, item('#/storage', 'storage', 'Stockage', 'storage'))),
    h('div', { class: 'nav-section' },
      h('p', { class: 'nav-heading', id: 'nav-h-toolkit' }, 'ToolKit'),
      h('div', { role: 'list', 'aria-labelledby': 'nav-h-toolkit' },
        TOOLS.map((t) => item(`#/tool/${t.id}`, t.id, t.title, `tool:${t.id}`)))),
    h('div', { class: 'nav-section nav-section--end' },
      item('#/history', 'history', 'Historique'),
      item('#/settings', 'settings', 'Réglages')));

  const updateBadges = () => {
    for (const a of nav.querySelectorAll('.nav-item')) {
      const key = a.dataset.badge;
      const badge = a.querySelector('.nav-badge');
      let text = '';
      if (key === 'storage') { if (state.disk) text = `${formatSize(state.disk.available)} libres`; }
      else if (key === 'apps' && state.appsLoaded) text = formatNumber(state.apps.length);
      else if (key.startsWith('tool:')) {
        const tool = key.slice(5);
        if (state.tools[tool]?.status === 'scanning') text = '…';
        else { const total = toolTotal(tool); if (total != null) text = total > 0 ? formatSize(total) : '0'; }
      }
      badge.textContent = text;
      badge.hidden = !text;
      const label = a.querySelector('.nav-label').textContent;
      a.setAttribute('aria-label', text ? `${label}, ${text}` : label);
    }
  };
  on('apps-loaded', updateBadges);
  on('tools-changed', updateBadges);
  on('storage-overview', updateBadges);
  if (!state.disk) api.diskOverview().then((o) => { if (o) { state.disk = o; emit('storage-overview', o); } }).catch(() => {});
  updateBadges();

  return {
    setActive(route) {
      for (const a of nav.querySelectorAll('.nav-item')) {
        const href = a.getAttribute('href').slice(1);
        const active = route === href || (href === '/apps' && route.startsWith('/apps/'));
        a.classList.toggle('is-active', active);
        if (active) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current');
      }
    },
  };
}
