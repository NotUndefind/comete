// Petits utilitaires DOM partagés : h(), cases à cocher, feuilles, toasts, icônes d'apps.

import { api } from './api.js';
import { icon } from './icons.js';

/** h('div', { class: 'x', onClick }, 'texte', enfant) */
export function h(tag, props, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'html') el.innerHTML = v;
    else if (k === 'dataset') Object.assign(el.dataset, v);
    else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2).toLowerCase(), v);
    else if (typeof v !== 'string' && k in el) el[k] = v;
    else el.setAttribute(k, v === true ? '' : v);
  }
  append(el, kids);
  return el;
}

/** Remplace le contenu en ignorant null/false. */
export function fill(el, ...kids) { el.replaceChildren(); append(el, kids); return el; }

function append(el, kids) {
  for (const k of kids.flat(Infinity)) {
    if (k == null || k === false) continue;
    el.append(k instanceof Node ? k : document.createTextNode(String(k)));
  }
}

export const svgIcon = (name, size) => h('span', { class: 'i', html: icon(name, size) });

/** Case à cocher native stylée. state: true | false | 'mixed' */
export function checkbox({ checked, label, onChange, tabIndex }) {
  const input = h('input', { type: 'checkbox', class: 'cb', 'aria-label': label, tabIndex });
  setCheck(input, checked);
  input.addEventListener('click', (e) => e.stopPropagation());
  input.addEventListener('change', () => onChange?.(input.checked));
  return input;
}

export function setCheck(input, state) {
  input.indeterminate = state === 'mixed';
  input.checked = state === true;
}

export function pill(text, tone = 'neutral', iconName) {
  return h('span', { class: `pill pill--${tone}` }, iconName && svgIcon(iconName, 11), text);
}

export function spinner(label = 'Chargement') {
  return h('span', { class: 'spinner', role: 'progressbar', 'aria-label': label });
}

export function button(text, { variant = 'secondary', iconName, onClick, size, attrs = {} } = {}) {
  return h('button', { type: 'button', class: `btn btn--${variant}${size ? ' btn--' + size : ''}`, onClick, ...attrs },
    iconName && svgIcon(iconName), text && h('span', null, text));
}

// ---------- Feuille modale (style sheet macOS) ----------
/**
 * Ouvre une feuille. build(close) retourne le contenu ; close(value) ferme et résout.
 * Retourne une Promise résolue avec la valeur passée à close (null si Échap).
 */
export function openSheet(build, { label = 'Confirmation', wide = false } = {}) {
  return new Promise((resolve) => {
    const dlg = h('dialog', { class: `sheet${wide ? ' sheet--wide' : ''}`, 'aria-label': label });
    let done = false;
    const close = (value = null) => {
      if (done) return; done = true;
      dlg.classList.add('is-closing');
      const end = () => { dlg.close(); dlg.remove(); resolve(value); };
      matchMedia('(prefers-reduced-motion: reduce)').matches ? end() : setTimeout(end, 160);
    };
    dlg.addEventListener('cancel', (e) => { e.preventDefault(); if (!dlg.dataset.locked) close(null); });
    dlg.append(build(close, dlg));
    document.body.append(dlg);
    dlg.showModal();
    const auto = dlg.querySelector('[autofocus]') || dlg.querySelector('.btn--primary, .btn--danger');
    auto?.focus();
  });
}

/** Choix du mode de suppression, partagé par toutes les confirmations. */
export function modeChooser(initial, onChange) {
  let mode = initial;
  const opt = (value, title, sub) => {
    const input = h('input', { type: 'radio', name: 'remove-mode', value, checked: value === mode,
      onChange: () => { mode = value; onChange?.(mode); } });
    return h('label', { class: 'mode-opt' }, input,
      h('span', { class: 'mode-opt-body' }, h('span', { class: 'mode-opt-title' }, title), h('span', { class: 'mode-opt-sub' }, sub)));
  };
  const el = h('fieldset', { class: 'mode-choice' },
    h('legend', { class: 'sr-only' }, 'Mode de suppression'),
    opt('trash', 'Mettre à la corbeille', 'Vous pourrez encore les récupérer.'),
    opt('permanent', 'Supprimer définitivement', 'Impossible à annuler.'));
  return { el, get: () => mode };
}

// ---------- Toasts ----------
export function toast(message, tone = 'neutral') {
  const box = document.getElementById('toasts');
  const t = h('div', { class: `toast toast--${tone}` }, message);
  box.append(t);
  setTimeout(() => { t.classList.add('is-leaving'); setTimeout(() => t.remove(), 250); }, 3200);
}

// ---------- Icônes d'apps (chargement paresseux + cache) ----------
const iconCache = new Map();
const observer = 'IntersectionObserver' in window
  ? new IntersectionObserver((entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        observer.unobserve(e.target);
        loadIcon(e.target);
      }
    }, { rootMargin: '200px' })
  : null;

function loadIcon(el) {
  const path = el.dataset.iconPath;
  if (!path) return;
  if (!iconCache.has(path)) iconCache.set(path, api.appIcon(path).catch(() => null));
  iconCache.get(path).then((url) => {
    if (!url) return;
    const img = new Image();
    img.alt = '';
    img.decoding = 'async';
    img.onload = () => { el.replaceChildren(img); el.classList.add('is-loaded'); };
    img.src = url;
  });
}

export function appIcon(app, size = 32) {
  const el = h('span', { class: 'app-icon', style: `--s:${size}px`, 'aria-hidden': 'true', dataset: { iconPath: app?.iconPath || '' } },
    h('span', { class: 'app-icon-ph' }, (app?.name || '?').slice(0, 1)));
  if (app?.iconPath) observer ? observer.observe(el) : loadIcon(el);
  return el;
}
