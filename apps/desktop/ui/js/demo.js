// Scénarios de démonstration pour les captures (mock navigateur uniquement).
// ?demo=select | multi | sheet | success | scan:<tool> | clean:<tool> | drop

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function waitFor(sel, timeout = 4000) {
  const t0 = performance.now();
  while (performance.now() - t0 < timeout) {
    const el = document.querySelector(sel);
    if (el && !el.disabled) return el;
    await sleep(50);
  }
  throw new Error(`[demo] introuvable : ${sel}`);
}
const enc = (p) => '#/apps/' + encodeURIComponent(p);

export async function run(demo) {
  const [name, arg] = demo.split(':');
  if (name === 'select' || name === 'multi') {
    await waitFor('.app-row:not(.is-skeleton)');
    for (const n of ['Docker', 'Zoom', 'VLC']) {
      document.querySelector(`.app-row[data-path="/Applications/${n}.app"] .cb`)?.click();
    }
    if (name === 'multi') (await waitFor('.list-foot .btn--primary')).click();
  }
  if (name === 'sheet' || name === 'success') {
    location.hash = enc('/Applications/Discord.app');
    (await waitFor('[data-action="uninstall"]')).click();
    if (name === 'success') { await sleep(300); (await waitFor('dialog .sheet-actions .btn:last-child')).click(); }
  }
  if (name === 'scan' || name === 'clean') {
    location.hash = '#/tool/' + arg;
    (await waitFor('[data-action="scan"]')).click();
    if (name === 'clean') { (await waitFor('[data-action="clean"]', 6000)).click(); }
  }
  if (name === 'drop') {
    document.getElementById('drop-overlay').classList.add('is-visible');
  }
}
