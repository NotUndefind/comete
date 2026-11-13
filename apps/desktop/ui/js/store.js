// État central minimal + petit bus d'événements.

export const state = {
  settings: null,
  apps: [],
  appsLoaded: false,
  diskAccess: true,
  /** chemins d'apps cochées dans la liste */
  selected: new Set(),
  query: '',
  sort: 'name-asc',
  source: 'all',
  /** résultats du ToolKit : { [tool]: { items, status: 'idle'|'scanning'|'done', error } } */
  tools: {},
};

const listeners = new Map();

export function on(topic, fn) {
  if (!listeners.has(topic)) listeners.set(topic, new Set());
  listeners.get(topic).add(fn);
  return () => listeners.get(topic).delete(fn);
}

export function emit(topic, data) {
  listeners.get(topic)?.forEach((fn) => fn(data));
}

export function toolTotal(tool) {
  const t = state.tools[tool];
  if (!t || t.status !== 'done') return null;
  return t.items.reduce((s, i) => s + (i.size || 0), 0);
}
