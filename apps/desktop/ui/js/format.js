// Formatage FR : tailles (unités décimales, comme le Finder) et dates relatives.

const UNITS = ['octets', 'Ko', 'Mo', 'Go', 'To'];
const nf0 = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });
const nf1 = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 1 });
const rtf = new Intl.RelativeTimeFormat('fr', { numeric: 'auto' });
const dayFmt = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long' });
const dayYearFmt = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' });
const timeFmt = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });

/** 1 234 567 → "1,2 Mo" */
export function formatSize(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 octet';
  let i = 0;
  let v = bytes;
  while (v >= 1000 && i < UNITS.length - 1) { v /= 1000; i++; }
  if (i === 0) return `${nf0.format(v)} ${v > 1 ? 'octets' : 'octet'}`;
  return `${(v < 10 ? nf1 : nf0).format(v)} ${UNITS[i]}`;
}

export function formatCount(n, singular, plural = singular + 's') {
  return `${nf0.format(n)} ${n > 1 ? plural : singular}`;
}

export function formatNumber(n) { return nf0.format(n); }

/** Secondes UNIX → "il y a 3 jours", "hier", "à l'instant". */
export function relativeDate(seconds, now = Date.now()) {
  if (seconds == null) return null;
  const diff = seconds * 1000 - now; // négatif = passé
  const abs = Math.abs(diff);
  const min = 60e3, hour = 60 * min, day = 24 * hour;
  if (abs < min) return "à l'instant";
  if (abs < hour) return rtf.format(Math.round(diff / min), 'minute');
  if (abs < day) return rtf.format(Math.round(diff / hour), 'hour');
  if (abs < 30 * day) return rtf.format(Math.round(diff / day), 'day');
  if (abs < 365 * day) return rtf.format(Math.round(diff / (30 * day)), 'month');
  return rtf.format(Math.round(diff / (365 * day)), 'year');
}

/** En-tête de journée pour l'historique : "Aujourd'hui", "Hier", "12 novembre". */
export function dayLabel(seconds, now = new Date()) {
  const d = new Date(seconds * 1000);
  const start = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const delta = Math.round((start(now) - start(d)) / 86400e3);
  if (delta === 0) return "Aujourd'hui";
  if (delta === 1) return 'Hier';
  return d.getFullYear() === now.getFullYear() ? dayFmt.format(d) : dayYearFmt.format(d);
}

export function timeOfDay(seconds) { return timeFmt.format(new Date(seconds * 1000)); }

/** Découpe un chemin en { name, dir } avec ~ pour le dossier personnel. */
export function splitPath(path) {
  const p = String(path).replace(/^\/Users\/[^/]+/, '~');
  const i = p.lastIndexOf('/');
  return { name: p.slice(i + 1) || p, dir: i > 0 ? p.slice(0, i) : '' };
}

export function basename(path) {
  return String(path).replace(/\/+$/, '').split('/').pop() || String(path);
}
