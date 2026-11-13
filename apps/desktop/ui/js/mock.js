// Données factices pour prévisualiser l'interface dans un navigateur.
// Paramètres d'URL utiles : ?theme=dark|light  ?split=0  ?fda=0  ?trashed=1

const q = new URLSearchParams(location.search);
const HOME = '/Users/demo';
const NOW = Math.floor(Date.now() / 1000);
const H = 3600, D = 86400;
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

function hash(s) {
  let h = 2166136261;
  for (const c of String(s)) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  return h >>> 0;
}
const sized = (seed, min, max) => Math.round(min + (hash(seed) % 1000) / 1000 * (max - min));

// ---------- Applications ----------
const RAW_APPS = [
  ['Slack', 'com.tinyspeck.slackmacgap', '4.41.105', 512e6, 'other', NOW - 2 * H, '#4A154B', '#E01E5A'],
  ['Spotify', 'com.spotify.client', '1.2.48', 398e6, 'other', NOW - D, '#1DB954', '#127A37'],
  ['Figma', 'com.figma.Desktop', '124.6.5', 421e6, 'other', NOW - 3 * D, '#1E1E1E', '#A259FF'],
  ['Discord', 'com.hnc.Discord', '0.0.325', 289e6, 'other', NOW - 140 * D, '#5865F2', '#3C45C4'],
  ['Notion', 'notion.id', '4.2.0', 334e6, 'other', NOW - 8 * D, '#FFFFFF', '#D9D6CF', '#111'],
  ['Visual Studio Code', 'com.microsoft.VSCode', '1.95.2', 612e6, 'other', NOW - 600, '#2C9FE8', '#1270B8'],
  ['Zoom', 'us.zoom.xos', '6.2.7', 254e6, 'other', NOW - 210 * D, '#2D8CFF', '#0B5CD6'],
  ['Docker', 'com.docker.docker', '4.35.1', 1.94e9, 'other', NOW - 45 * D, '#1D91E6', '#0B6BB3'],
  ['Xcode', 'com.apple.dt.Xcode', '16.1', 11.8e9, 'appStore', NOW - 12 * D, '#1F8BF0', '#0A4FA8'],
  ['Pixelmator Pro', 'com.pixelmatorteam.pixelmator.x', '3.6.11', 640e6, 'appStore', NOW - 95 * D, '#F55A3C', '#B8226E'],
  ['The Unarchiver', 'com.macpaw.site.theunarchiver', '4.3.8', 32e6, 'appStore', NOW - 30 * D, '#C78B3A', '#8A5A1C'],
  ['Things 3', 'com.culturedcode.ThingsMac', '3.21', 98e6, 'appStore', NOW - 7 * H, '#3D8BF7', '#1D5CC9'],
  ['Rectangle', 'com.knollsoft.Rectangle', '0.84', 18e6, 'user', NOW - D, '#3E3E46', '#1D1D22'],
  ['VLC', 'org.videolan.vlc', '3.0.21', 196e6, 'other', NOW - 320 * D, '#FF8800', '#E35A00'],
  ['Safari', 'com.apple.Safari', '18.1', 14e6, 'apple', NOW - H, '#2EA6F7', '#1165D6'],
  ['Pages', 'com.apple.iWork.Pages', '14.2', 562e6, 'apple', NOW - 60 * D, '#FF9F0A', '#E06A00'],
  ['Moniteur d’activité', 'com.apple.ActivityMonitor', '10.14', 9e6, 'utility', NOW - 5 * D, '#2E2E2E', '#101010'],
  ['Terminal', 'com.apple.Terminal', '2.14', 11e6, 'utility', NOW - 1800, '#2B2B2B', '#0C0C0C'],
];

const ICON_COLORS = new Map();

function appPath(name, source) {
  if (source === 'utility') return `/System/Applications/Utilities/${name}.app`;
  if (source === 'apple' && name !== 'Safari') return `/System/Applications/${name}.app`;
  if (source === 'user') return `${HOME}/Applications/${name}.app`;
  return `/Applications/${name}.app`;
}

let APPS = RAW_APPS.map(([name, bundleId, version, size, source, lastUsed, c1, c2, fg]) => {
  const path = appPath(name, source);
  const iconPath = `${path}/Contents/Resources/AppIcon.icns`;
  ICON_COLORS.set(iconPath, { c1, c2, fg: fg || '#fff', letter: name[0] });
  return { name, bundleId, version, path, iconPath, size, source, lastUsed, teamId: null };
});

function iconSvg({ c1, c2, fg, letter }) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${c1}"/><stop offset="1" stop-color="${c2}"/></linearGradient></defs>
<rect x="10" y="10" width="108" height="108" rx="25" fill="url(#g)"/>
<rect x="10.5" y="10.5" width="107" height="107" rx="24.5" fill="none" stroke="rgba(0,0,0,.12)"/>
<text x="64" y="84" text-anchor="middle" font-family="-apple-system, Helvetica" font-weight="600" font-size="56" fill="${fg}">${letter}</text></svg>`;
  return 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
}

// ---------- Restes ----------
function leftoversFor(app) {
  const id = app.bundleId || app.name;
  const n = app.name;
  const L = [];
  const add = (path, kind, min, max, extra = {}) =>
    L.push({ path, kind, size: sized(path, min, max), selected: kind !== 'importantFiles', needsAdmin: false, ...extra });
  add(`${HOME}/Library/Application Support/${n}`, 'supportFiles', 2e6, 480e6);
  add(`${HOME}/Library/Application Scripts/${id}`, 'supportFiles', 4e3, 60e3);
  add(`${HOME}/Library/Caches/${id}`, 'caches', 5e6, 260e6);
  add(`${HOME}/Library/Caches/${id}.ShipIt`, 'caches', 1e6, 90e6);
  add(`${HOME}/Library/HTTPStorages/${id}`, 'caches', 20e3, 3e6);
  add(`${HOME}/Library/WebKit/${id}`, 'caches', 100e3, 12e6);
  add(`${HOME}/Library/Preferences/${id}.plist`, 'preferences', 1e3, 40e3);
  add(`${HOME}/Library/Preferences/ByHost/${id}.ABC123.plist`, 'preferences', 500, 8e3);
  if (app.source === 'appStore' || hash(id) % 2) {
    add(`${HOME}/Library/Containers/${id}`, 'containers', 1e6, 140e6);
    add(`${HOME}/Library/Group Containers/group.${id}`, 'containers', 200e3, 30e6);
  }
  add(`${HOME}/Library/Logs/${n}`, 'logs', 50e3, 25e6);
  add(`${HOME}/Library/Saved Application State/${id}.savedState`, 'savedState', 10e3, 900e3);
  if (hash(id) % 3 !== 0) {
    add(`${HOME}/Library/LaunchAgents/${id}.updater.plist`, 'launchAgents', 400, 2e3);
    add(`/Library/LaunchDaemons/${id}.helper.plist`, 'launchAgents', 400, 2e3, { needsAdmin: true });
    add(`/Library/PrivilegedHelperTools/${id}.helper`, 'launchAgents', 200e3, 3e6, { needsAdmin: true });
  }
  if (hash(id) % 4 === 1) add(`${HOME}/Library/Internet Plug-Ins/${n}.plugin`, 'plugins', 1e6, 18e6);
  if (app.source !== 'appStore') add(`/private/var/db/receipts/${id}.pkg.bom`, 'receipts', 2e3, 120e3, { needsAdmin: true });
  if (hash(id) % 2 === 0) add(`${HOME}/Documents/${n}`, 'importantFiles', 1e6, 90e6);
  return L;
}

// ---------- Outils ----------
function toolItems(tool) {
  const it = (path, label, group, size, modified, extra = {}) =>
    ({ path, label, group, size, modified, category: null, selected: true, ...extra });
  switch (tool) {
    case 'unusedApps':
      return APPS.filter((a) => a.lastUsed && NOW - a.lastUsed > settings.unusedDays * D && a.source !== 'apple')
        .map((a) => it(a.path, a.name, 'Pas ouvertes depuis plus de ' + settings.unusedDays + ' jours', a.size, a.lastUsed, { selected: false }));
    case 'remains':
      return [
        it(`${HOME}/Library/Application Support/Adobe Creative Cloud`, 'Adobe Creative Cloud', 'Adobe Creative Cloud', 1.21e9, NOW - 200 * D),
        it(`${HOME}/Library/Caches/com.adobe.acc.AdobeCreativeCloud`, 'Caches', 'Adobe Creative Cloud', 310e6, NOW - 200 * D),
        it(`${HOME}/Library/Preferences/com.adobe.acc.plist`, 'Préférences', 'Adobe Creative Cloud', 22e3, NOW - 200 * D),
        it(`${HOME}/Library/Application Support/Microsoft Teams`, 'Microsoft Teams', 'Microsoft Teams', 684e6, NOW - 95 * D),
        it(`${HOME}/Library/Containers/com.microsoft.teams2`, 'Conteneur', 'Microsoft Teams', 212e6, NOW - 95 * D),
        it(`${HOME}/Library/Application Support/Skype`, 'Skype', 'Skype', 148e6, NOW - 400 * D),
        it(`${HOME}/Library/Logs/Skype`, 'Journaux', 'Skype', 9e6, NOW - 400 * D),
      ];
    case 'caches':
      return [
        ['Google Chrome', 820e6], ['Spotify', 1.42e9], ['Slack', 264e6], ['Figma', 188e6],
        ['Homebrew', 2.1e9], ['pip', 512e6], ['npm', 1.06e9], ['Safari', 96e6], ['CloudKit', 74e6],
      ].map(([n, s], i) => it(`${HOME}/Library/Caches/${n}`, n, i < 4 || i === 7 ? 'Apps' : i < 7 ? 'Outils de développement' : 'Système', s, NOW - i * D));
    case 'logs':
      return [
        it(`${HOME}/Library/Logs/DiagnosticReports`, 'Rapports de diagnostic', 'Rapports de plantage', 48e6, NOW - 2 * D),
        it(`${HOME}/Library/Logs/CrashReporter`, 'CrashReporter', 'Rapports de plantage', 12e6, NOW - 9 * D),
        it(`${HOME}/Library/Logs/Slack`, 'Slack', 'Journaux des apps', 31e6, NOW - H),
        it(`${HOME}/Library/Logs/zoom.us`, 'Zoom', 'Journaux des apps', 74e6, NOW - 210 * D),
        it(`${HOME}/Library/Logs/JetBrains`, 'JetBrains', 'Journaux des apps', 140e6, NOW - 30 * D),
      ];
    case 'browsers':
      return [
        it(`${HOME}/Library/Caches/Google/Chrome`, 'Cache', 'Google Chrome', 820e6, NOW - H),
        it(`${HOME}/Library/Application Support/Google/Chrome/Default/Service Worker`, 'Service Workers', 'Google Chrome', 410e6, NOW - H),
        it(`${HOME}/Library/Application Support/Google/Chrome/Default/History`, 'Historique', 'Google Chrome', 48e6, NOW - H, { selected: false }),
        it(`${HOME}/Library/Caches/com.apple.Safari`, 'Cache', 'Safari', 96e6, NOW - 2 * H),
        it(`${HOME}/Library/Safari/History.db`, 'Historique', 'Safari', 22e6, NOW - 2 * H, { selected: false }),
        it(`${HOME}/Library/Caches/Firefox/Profiles`, 'Cache', 'Firefox', 230e6, NOW - 20 * D),
      ];
    case 'installationFiles':
      return [
        it(`${HOME}/Downloads/Docker.dmg`, 'Docker.dmg', 'Images disque', 612e6, NOW - 45 * D),
        it(`${HOME}/Downloads/Figma.dmg`, 'Figma.dmg', 'Images disque', 198e6, NOW - 70 * D),
        it(`${HOME}/Downloads/VLC-3.0.21.dmg`, 'VLC-3.0.21.dmg', 'Images disque', 58e6, NOW - 320 * D),
        it(`${HOME}/Downloads/Zoom.pkg`, 'Zoom.pkg', 'Paquets', 92e6, NOW - 210 * D),
        it(`${HOME}/Downloads/Python-3.13.pkg`, 'Python-3.13.pkg', 'Paquets', 64e6, NOW - 100 * D),
      ];
    case 'mailDownloads':
      return [
        it(`${HOME}/Library/Containers/com.apple.mail/Data/Library/Mail Downloads/A1/Devis-2026.pdf`, 'Devis-2026.pdf', 'Documents', 2.4e6, NOW - 12 * D),
        it(`${HOME}/Library/Containers/com.apple.mail/Data/Library/Mail Downloads/B2/Photos-vacances.zip`, 'Photos-vacances.zip', 'Archives', 148e6, NOW - 80 * D),
        it(`${HOME}/Library/Containers/com.apple.mail/Data/Library/Mail Downloads/C3/Présentation.key`, 'Présentation.key', 'Documents', 36e6, NOW - 40 * D),
      ];
    case 'screenshots':
      return Array.from({ length: 9 }, (_, i) => {
        const vid = i % 4 === 3;
        const name = vid ? `Enregistrement de l’écran ${i + 1}.mov` : `Capture d’écran ${i + 1}.png`;
        return it(`${HOME}/Desktop/${name}`, name, vid ? 'Enregistrements' : 'Captures', vid ? sized(name, 40e6, 400e6) : sized(name, 400e3, 6e6), NOW - i * 9 * D);
      });
    case 'unwantedFiles': {
      const F = [
        ['Montage-final.mov', 'movies', 'Movies', 4.8e9, 400], ['Rushes-tournage.mp4', 'movies', 'Movies', 2.2e9, 160],
        ['Sauvegarde-2024.zip', 'archives', 'Documents', 3.1e9, 500], ['Projet-photo.tar.gz', 'archives', 'Downloads', 890e6, 40],
        ['Ubuntu-24.04.iso', 'executables', 'Downloads', 6.1e9, 220], ['Windows11.vmdk', 'other', 'VMs', 21.4e9, 90],
        ['Album-live.flac', 'audios', 'Music', 680e6, 700], ['Panorama.tiff', 'pictures', 'Pictures', 410e6, 20],
        ['Rapport-annuel.pdf', 'documents', 'Documents', 160e6, 8], ['Install-Logic.pkg', 'packages', 'Downloads', 1.3e9, 300],
      ];
      const label = { movies: 'Vidéos', archives: 'Archives', executables: 'Exécutables', other: 'Autres', audios: 'Audio', pictures: 'Images', documents: 'Documents', packages: 'Paquets' };
      return F.map(([n, cat, dir, s, age]) => it(`${HOME}/${dir}/${n}`, n, label[cat], s, NOW - age * D, { category: cat, selected: false }));
    }
    case 'xcodeJunk':
      return [
        it(`${HOME}/Library/Developer/Xcode/DerivedData`, 'DerivedData', 'DerivedData', 14.2e9, NOW - D),
        it(`${HOME}/Library/Developer/Xcode/Archives/2025`, 'Archives 2025', 'Archives', 3.4e9, NOW - 300 * D, { selected: false }),
        it(`${HOME}/Library/Developer/Xcode/iOS DeviceSupport/17.5`, 'iOS 17.5', 'Symboles d’appareils', 4.1e9, NOW - 200 * D),
        it(`${HOME}/Library/Developer/Xcode/iOS DeviceSupport/18.0`, 'iOS 18.0', 'Symboles d’appareils', 4.3e9, NOW - 60 * D),
        it(`${HOME}/Library/Developer/CoreSimulator/Caches`, 'Caches des simulateurs', 'Simulateurs', 2.7e9, NOW - 3 * D),
      ];
    default:
      return [];
  }
}

// ---------- État du mock ----------
let settings = {
  includeAppleApps: true, includeUtilities: true, includeUserApps: true, showVersion: true,
  removeMode: 'trash', quitAfterRemoval: false, sounds: true, watcher: true,
  theme: q.get('theme') || 'system', splitView: q.get('split') !== '0',
  unusedDays: 90, largeFileBytes: 100 * 1024 * 1024,
};
let diskAccessChecks = 0;
const running = new Set(['/Applications/Slack.app']);
let history = [
  { date: NOW - 2 * H, title: 'Caches', bundleId: null, mode: 'trash', paths: Array(14).fill('x'), freed: 2.61e9 },
  { date: NOW - 5 * H, title: 'Microsoft Teams', bundleId: 'com.microsoft.teams2', mode: 'trash', paths: Array(23).fill('x'), freed: 1.12e9 },
  { date: NOW - 28 * H, title: 'Déchets Xcode', bundleId: null, mode: 'permanent', paths: Array(6).fill('x'), freed: 18.4e9 },
  { date: NOW - 3 * D, title: 'Adobe Acrobat Reader', bundleId: 'com.adobe.Reader', mode: 'trash', paths: Array(31).fill('x'), freed: 912e6 },
  { date: NOW - 9 * D, title: 'Fichiers d’installation', bundleId: null, mode: 'trash', paths: Array(4).fill('x'), freed: 1.4e9 },
  { date: NOW - 41 * D, title: 'Google Drive', bundleId: 'com.google.drivefs', mode: 'permanent', paths: Array(17).fill('x'), freed: 640e6 },
];
const listeners = new Map();

function report(paths, sizeOf) {
  const removed = [], failed = [];
  let freed = 0;
  for (const p of paths) {
    if (/^\/(Library|private)\//.test(p)) failed.push({ path: p, reason: 'Permission refusée', needsAdmin: true });
    else { removed.push(p); freed += sizeOf(p); }
  }
  return { removed, failed, freed };
}

function sizeOfPath(p) {
  const a = APPS.find((x) => x.path === p);
  if (a) return a.size;
  for (const app of APPS) { const l = leftoversFor(app).find((x) => x.path === p); if (l) return l.size; }
  for (const t of ['remains', 'caches', 'logs', 'browsers', 'installationFiles', 'mailDownloads', 'screenshots', 'unwantedFiles', 'xcodeJunk']) {
    const i = toolItems(t).find((x) => x.path === p); if (i) return i.size;
  }
  return sized(p, 1e5, 5e7);
}

// ---------- Stockage ----------
const STORAGE = [
  { id: 'applications', label: 'Applications', paths: ['/Applications'], size: 61.4e9, count: 118, top: [
    ['Xcode.app', 'Applications', 11.8e9], ['Final Cut Pro.app', 'Applications', 6.1e9], ['Docker.app', 'Applications', 1.94e9],
    ['Visual Studio Code.app', 'Applications', 612e6], ['Pixelmator Pro.app', 'Applications', 640e6], ['Pages.app', 'Applications', 562e6],
    ['Slack.app', 'Applications', 512e6], ['Figma.app', 'Applications', 421e6]].sort((a, b) => b[2] - a[2]) },
  { id: 'documents', label: 'Documents', paths: [`${HOME}/Documents`, `${HOME}/Desktop`], size: 24.7e9, count: 4312, top: [
    ['Sauvegarde-2024.zip', 'Documents', 3.1e9], ['Montage-final.mov', 'Documents', 2.4e9], ['Archive-comptabilité.zip', 'Documents/Admin', 1.3e9],
    ['Rushes-tournage.mp4', 'Desktop', 1.1e9], ['Mémoire-thèse.pdf', 'Documents/Études', 420e6], ['Maquettes-v3.sketch', 'Documents/Projets', 318e6],
    ['Rapport-annuel.pdf', 'Documents', 160e6], ['Présentation.key', 'Documents/Projets', 96e6]] },
  { id: 'downloads', label: 'Téléchargements', paths: [`${HOME}/Downloads`], size: 18.3e9, count: 641, top: [
    ['Ubuntu-24.04.iso', 'Downloads', 6.1e9], ['Install-Logic.pkg', 'Downloads', 1.3e9], ['Docker.dmg', 'Downloads', 612e6],
    ['Projet-photo.tar.gz', 'Downloads', 890e6], ['Figma.dmg', 'Downloads', 198e6], ['Zoom.pkg', 'Downloads', 92e6],
    ['Python-3.13.pkg', 'Downloads', 64e6], ['VLC-3.0.21.dmg', 'Downloads', 58e6]].sort((a, b) => b[2] - a[2]) },
  { id: 'media', label: 'Photos et médias', paths: [`${HOME}/Pictures`, `${HOME}/Movies`, `${HOME}/Music`], size: 47.2e9, count: 26840, top: [
    ['Photothèque.photoslibrary', 'Pictures', 31.6e9], ['Séance-studio.fcpbundle', 'Movies', 5.4e9], ['Bibliothèque Musique', 'Music/Music', 4.2e9],
    ['Voyage-Japon.mov', 'Movies', 1.9e9], ['Album-live.flac', 'Music', 680e6], ['Panorama.tiff', 'Pictures', 410e6],
    ['Capture-bureau.mov', 'Movies', 286e6], ['Pochette.psd', 'Pictures', 142e6]] },
  { id: 'developer', label: 'Développement', paths: [`${HOME}/Library/Developer`, `${HOME}/dev`], size: 38.5e9, count: 92310, top: [
    ['DerivedData', 'Library/Developer/Xcode', 14.2e9], ['iOS 18.0', 'Library/Developer/Xcode/iOS DeviceSupport', 4.3e9], ['iOS 17.5', 'Library/Developer/Xcode/iOS DeviceSupport', 4.1e9],
    ['Archives', 'Library/Developer/Xcode', 3.4e9], ['CoreSimulator', 'Library/Developer', 2.7e9], ['node_modules', 'dev/comete-web', 1.6e9],
    ['target', 'dev/comete', 1.2e9], ['.venv', 'dev/ml-notes', 880e6]] },
  { id: 'caches', label: 'Caches', paths: [`${HOME}/Library/Caches`], size: 14.8e9, count: 1894, top: [
    ['Homebrew', 'Library/Caches', 2.1e9], ['Spotify', 'Library/Caches', 1.42e9], ['npm', 'Library/Caches', 1.06e9],
    ['Google', 'Library/Caches', 820e6], ['pip', 'Library/Caches', 512e6], ['Slack', 'Library/Caches', 264e6],
    ['Figma', 'Library/Caches', 188e6], ['com.apple.Safari', 'Library/Caches', 96e6]] },
  { id: 'mail', label: 'Mail', paths: [`${HOME}/Library/Mail`], size: 6.2e9, count: 48120, top: [
    ['V10', 'Library/Mail', 5.8e9], ['Envelope Index', 'Library/Mail/V10/MailData', 210e6], ['Pièces jointes', 'Library/Containers/com.apple.mail', 148e6],
    ['Signatures', 'Library/Mail/V10/MailData', 38e6]] },
  { id: 'trash', label: 'Corbeille', paths: [`${HOME}/.Trash`], size: 3.4e9, count: 27, top: [
    ['Spotify.app', '.Trash', 398e6], ['Ancien-projet.zip', '.Trash', 1.8e9], ['Capture d’écran 4.png', '.Trash', 3.2e6]].sort((a, b) => b[2] - a[2]) },
];

export async function invoke(cmd, args) {
  switch (cmd) {
    case 'get_settings': await wait(20); return { ...settings };
    case 'set_settings': settings = { ...settings, ...args.settings }; return { ...settings };
    case 'list_apps': await wait(250); return APPS.filter((a) =>
      (settings.includeAppleApps || a.source !== 'apple') &&
      (settings.includeUtilities || a.source !== 'utility') &&
      (settings.includeUserApps || a.source !== 'user')).map((a) => ({ ...a }));
    case 'app_icon': await wait(30 + Math.random() * 120); {
      const c = ICON_COLORS.get(args.iconPath); return c ? iconSvg(c) : null;
    }
    case 'inspect_app': {
      await wait(120);
      const name = args.path.split('/').pop().replace(/\.app$/, '');
      const known = RAW_APPS.find((r) => r[0] === name);
      const base = APPS.find((a) => a.name === name);
      if (base) return { ...base, path: args.path };
      return { name, bundleId: `com.example.${name.toLowerCase()}`, version: '1.0', path: args.path, iconPath: null, size: 80e6, source: 'other', lastUsed: null, teamId: null, known };
    }
    case 'find_leftovers': {
      await wait(500);
      const name = args.appPath.split('/').pop().replace(/\.app$/, '');
      const app = APPS.find((a) => a.name === name) || { name, bundleId: `com.example.${name.toLowerCase()}`, source: 'other' };
      return leftoversFor(app);
    }
    case 'running_pids': await wait(40); return running.has(args.appPath) ? [4182, 4190] : [];
    case 'quit_app': await wait(500); running.delete(args.appPath); return true;
    case 'uninstall': {
      await wait(900);
      const r = report([args.appPath, ...args.leftovers], sizeOfPath);
      APPS = APPS.filter((a) => a.path !== args.appPath);
      history.unshift({ date: Math.floor(Date.now() / 1000), title: args.name, bundleId: args.bundleId, mode: args.mode, paths: r.removed, freed: r.freed });
      return r;
    }
    case 'scan_tool': await wait(700 + Math.random() * 600); return toolItems(args.tool);
    case 'remove_items': {
      await wait(700);
      const r = report(args.paths, sizeOfPath);
      history.unshift({ date: Math.floor(Date.now() / 1000), title: args.title, bundleId: null, mode: args.mode, paths: r.removed, freed: r.freed });
      return r;
    }
    case 'remove_with_admin': await wait(900); return { removed: args.paths, failed: [], freed: args.paths.reduce((s, p) => s + sizeOfPath(p), 0) };
    case 'history': await wait(60); return history.map((h) => ({ ...h }));
    case 'clear_history': history = []; return null;
    case 'reveal': console.info('[mock] Afficher dans le Finder :', args.path); return null;
    case 'disk_access': await wait(150); diskAccessChecks++; return q.get('fda') === '0' ? diskAccessChecks > 1 : true;
    case 'open_disk_access_settings': console.info('[mock] Ouverture des Réglages'); return null;
    case 'set_watcher': settings.watcher = !!args.enabled; return settings.watcher;
    case 'pending_trashed': return q.get('trashed') === '1' ? [`${HOME}/.Trash/Spotify.app`] : [];
    case 'disk_overview': await wait(120); return { name: 'Macintosh HD', total: 494e9, available: 182e9 };
    case 'storage_categories': await wait(80); return STORAGE.map(({ id, label, paths }) => ({ id, label, paths }));
    case 'storage_measure': {
      await wait(300 + Math.random() * 1200);
      const c = STORAGE.find((x) => x.id === args.id);
      if (!c) throw new Error('catégorie inconnue');
      return { id: c.id, size: c.size, count: c.count, top: c.top.map(([name, dir, size]) => ({ path: `${HOME}/${dir}/${name}`, name, size })) };
    }
    default: throw new Error(`[mock] commande inconnue : ${cmd}`);
  }
}

export async function listen(event, handler) {
  if (!listeners.has(event)) listeners.set(event, new Set());
  listeners.get(event).add(handler);
  return () => listeners.get(event).delete(handler);
}

/** Pour tester : émet un événement comme le ferait Rust. */
export function emit(event, payload) {
  listeners.get(event)?.forEach((h) => h({ event, payload }));
}
window.__cometeMock = { emit };
