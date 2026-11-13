// Réglages : chaque changement est envoyé à set_settings.

import { api } from '../api.js';
import { state, emit } from '../store.js';
import { h, toast } from '../ui.js';

let uid = 0;

export function mountSettings(el) {
  const s = () => state.settings;

  async function save(patch, { reloadApps = false } = {}) {
    const prev = state.settings;
    state.settings = { ...prev, ...patch };
    emit('settings-changed', patch);
    try {
      state.settings = await api.setSettings(state.settings);
      emit('settings-changed', {});
      if (reloadApps) emit('apps-changed');
    } catch (err) {
      state.settings = prev;
      emit('settings-changed', {});
      toast(`Réglage non enregistré : ${err}`, 'red');
      render();
    }
  }

  function row(title, desc, control, id) {
    return h('div', { class: 'set-row' },
      h('div', { class: 'set-text' },
        h('label', { class: 'set-title', for: id }, title),
        desc && h('p', { class: 'set-desc', id: id + '-d' }, desc)),
      h('div', { class: 'set-control' }, control));
  }

  function toggle(key, title, desc, opts = {}) {
    const id = `set-${++uid}`;
    const input = h('input', { type: 'checkbox', role: 'switch', class: 'switch', id, checked: !!s()[key], 'aria-describedby': desc ? id + '-d' : null });
    input.addEventListener('change', async () => {
      if (opts.onToggle) return opts.onToggle(input);
      save({ [key]: input.checked }, opts);
    });
    return row(title, desc, input, id);
  }

  function segmented(key, title, desc, options) {
    const id = `set-${++uid}`;
    const group = h('div', { class: 'segmented', role: 'radiogroup', 'aria-labelledby': id + '-l' });
    for (const [value, label] of options) {
      const b = h('button', { type: 'button', class: 'seg-btn', role: 'radio', 'aria-checked': String(s()[key] === value), tabIndex: s()[key] === value ? 0 : -1 }, label);
      b.addEventListener('click', () => {
        for (const x of group.children) { x.setAttribute('aria-checked', String(x === b)); x.tabIndex = x === b ? 0 : -1; }
        save({ [key]: value });
      });
      group.append(b);
    }
    group.addEventListener('keydown', (e) => {
      if (!['ArrowLeft', 'ArrowRight'].includes(e.key)) return;
      const btns = [...group.children];
      const i = btns.findIndex((x) => x.getAttribute('aria-checked') === 'true');
      const next = btns[(i + (e.key === 'ArrowRight' ? 1 : btns.length - 1)) % btns.length];
      next.click(); next.focus();
    });
    return h('div', { class: 'set-row' },
      h('div', { class: 'set-text' }, h('span', { class: 'set-title', id: id + '-l' }, title), desc && h('p', { class: 'set-desc' }, desc)),
      h('div', { class: 'set-control' }, group));
  }

  function number(key, title, desc, { unit, min, max, step = 1, toUi = (v) => v, fromUi = (v) => v }) {
    const id = `set-${++uid}`;
    const input = h('input', { type: 'number', class: 'num-input num', id, min, max, step, value: String(toUi(s()[key])), 'aria-describedby': id + '-d' });
    input.addEventListener('change', () => {
      let v = Math.round(Number(input.value));
      if (!Number.isFinite(v)) v = toUi(s()[key]);
      v = Math.min(max, Math.max(min, v));
      input.value = String(v);
      save({ [key]: fromUi(v) });
    });
    return row(title, desc, h('span', { class: 'num-field' }, input, h('span', { class: 'num-unit' }, unit)), id);
  }

  const group = (title, ...rows) => h('section', { class: 'set-group', 'aria-label': title },
    h('h2', { class: 'set-group-title' }, title), h('div', { class: 'set-box' }, rows));

  function render() {
    el.replaceChildren(h('section', { class: 'pane pane--full' },
      h('header', { class: 'view-head', 'data-tauri-drag-region': '' },
        h('div', { class: 'view-head-text' }, h('h1', { class: 'view-title' }, 'Réglages'))),
      h('div', { class: 'scroll settings-body' },
        group('Apparence',
          segmented('theme', 'Thème', null, [['system', 'Système'], ['light', 'Clair'], ['dark', 'Sombre']]),
          toggle('splitView', 'Vue partagée', 'Afficher la liste des apps et le détail côte à côte.'),
          toggle('showVersion', 'Afficher les versions', 'Le numéro de version apparaît sous le nom de chaque app.')),
        group('Liste des apps',
          toggle('includeUserApps', 'Apps de votre dossier personnel', 'Inclure les apps installées dans ~/Applications.', { reloadApps: true }),
          toggle('includeAppleApps', 'Apps Apple', 'Inclure les apps fournies avec macOS. La plupart ne peuvent pas être supprimées.', { reloadApps: true }),
          toggle('includeUtilities', 'Utilitaires', 'Inclure les apps du dossier Utilitaires.', { reloadApps: true })),
        group('Suppression',
          segmented('removeMode', 'Mode par défaut', 'Vous pourrez toujours changer au moment de confirmer.', [['trash', 'Corbeille'], ['permanent', 'Définitif']]),
          toggle('quitAfterRemoval', 'Quitter Comète après une désinstallation', null),
          toggle('sounds', 'Sons', 'Jouer un son quand une suppression est terminée.')),
        group('Surveillance',
          toggle('watcher', 'Surveiller la corbeille', 'Quand vous mettez une app à la corbeille dans le Finder, Comète propose de supprimer ses restes.', {
            onToggle: async (input) => {
              input.disabled = true;
              try {
                const effective = await api.setWatcher(input.checked);
                input.checked = effective;
                await save({ watcher: effective });
              } catch (err) { input.checked = !input.checked; toast(`Surveillance indisponible : ${err}`, 'red'); }
              input.disabled = false;
            },
          })),
        group('Seuils',
          number('unusedDays', 'Apps inutilisées', 'Une app est considérée inutilisée si elle n’a pas été ouverte depuis ce nombre de jours.', { unit: 'jours', min: 7, max: 3650 }),
          number('largeFileBytes', 'Fichiers volumineux', 'Taille minimale d’un fichier pour apparaître dans l’outil Fichiers volumineux.', {
            unit: 'Mo', min: 10, max: 100000, step: 10,
            toUi: (b) => Math.round(b / 1048576), fromUi: (mo) => mo * 1048576,
          })))));
  }

  render();
  return {};
}
