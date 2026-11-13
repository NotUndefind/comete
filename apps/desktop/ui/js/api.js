// Pont vers Rust. Si window.__TAURI__ est absent (navigateur), on bascule sur un mock.

const tauri = window.__TAURI__;
export const isMock = !tauri?.core?.invoke;

let mockModule = null;
async function mock() {
  if (!mockModule) mockModule = await import('./mock.js');
  return mockModule;
}

export async function invoke(cmd, args = {}) {
  if (!isMock) return tauri.core.invoke(cmd, args);
  return (await mock()).invoke(cmd, args);
}

/** Retourne une fonction de désabonnement (async côté Tauri). */
export async function listen(event, handler) {
  if (!isMock) return tauri.event.listen(event, handler);
  return (await mock()).listen(event, handler);
}

// Raccourcis typés (cf. docs/contract.md)
export const api = {
  getSettings: () => invoke('get_settings'),
  setSettings: (settings) => invoke('set_settings', { settings }),
  listApps: () => invoke('list_apps'),
  appIcon: (iconPath) => invoke('app_icon', { iconPath }),
  inspectApp: (path) => invoke('inspect_app', { path }),
  findLeftovers: (appPath) => invoke('find_leftovers', { appPath }),
  runningPids: (appPath) => invoke('running_pids', { appPath }),
  quitApp: (appPath, bundleId) => invoke('quit_app', { appPath, bundleId }),
  uninstall: ({ appPath, name, bundleId, leftovers, mode }) =>
    invoke('uninstall', { appPath, name, bundleId: bundleId ?? null, leftovers, mode }),
  scanTool: (tool) => invoke('scan_tool', { tool }),
  removeItems: (title, paths, mode) => invoke('remove_items', { title, paths, mode }),
  removeWithAdmin: (paths) => invoke('remove_with_admin', { paths }),
  history: () => invoke('history'),
  clearHistory: () => invoke('clear_history'),
  reveal: (path) => invoke('reveal', { path }),
  diskAccess: () => invoke('disk_access'),
  openDiskAccessSettings: () => invoke('open_disk_access_settings'),
  setWatcher: (enabled) => invoke('set_watcher', { enabled }),
  pendingTrashed: () => invoke('pending_trashed'),
  diskOverview: () => invoke('disk_overview'),
  storageCategories: () => invoke('storage_categories'),
  storageMeasure: (id) => invoke('storage_measure', { id }),
};
