// Icônes SVG au trait (16px, stroke 1.5, currentColor).

const svg = (body, size = 16) =>
  `<svg class="icon" width="${size}" height="${size}" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">${body}</svg>`;

const P = {
  apps: '<rect x="2" y="2" width="5" height="5" rx="1.4"/><rect x="9" y="2" width="5" height="5" rx="1.4"/><rect x="2" y="9" width="5" height="5" rx="1.4"/><rect x="9" y="9" width="5" height="5" rx="1.4"/>',
  unusedApps: '<path d="M13.2 9.6A5.6 5.6 0 0 1 6.4 2.8a5.6 5.6 0 1 0 6.8 6.8Z"/><path d="M10.5 2.5h2.5l-2.5 3h2.5"/>',
  remains: '<path d="M2.5 5.5 8 2.5l5.5 3L8 8.5Z"/><path d="m2.5 8.5 5.5 3 5.5-3"/><path d="m2.5 11 5.5 3 5.5-3" opacity=".55"/>',
  caches: '<ellipse cx="8" cy="3.8" rx="5" ry="1.8"/><path d="M3 3.8v8.4c0 1 2.2 1.8 5 1.8s5-.8 5-1.8V3.8"/><path d="M3 8c0 1 2.2 1.8 5 1.8S13 9 13 8"/>',
  logs: '<path d="M4 1.8h5.5L12.5 5v9.2H4Z"/><path d="M9.5 1.8V5h3"/><path d="M6 8h4.5M6 10.3h4.5M6 12.5h2.5"/>',
  browsers: '<circle cx="8" cy="8" r="6"/><path d="M2 8h12"/><path d="M8 2c1.7 1.7 2.5 3.7 2.5 6S9.7 12.3 8 14C6.3 12.3 5.5 10.3 5.5 8S6.3 3.7 8 2Z"/>',
  installationFiles: '<path d="M2.5 9.5v3a1.5 1.5 0 0 0 1.5 1.5h8a1.5 1.5 0 0 0 1.5-1.5v-3"/><path d="M8 2v8"/><path d="m4.8 7 3.2 3.2L11.2 7"/>',
  mailDownloads: '<rect x="1.8" y="3.5" width="12.4" height="9" rx="1.6"/><path d="m2.3 4.5 5.7 4.3 5.7-4.3"/>',
  screenshots: '<path d="M2 5V3.5A1.5 1.5 0 0 1 3.5 2H5M11 2h1.5A1.5 1.5 0 0 1 14 3.5V5M14 11v1.5a1.5 1.5 0 0 1-1.5 1.5H11M5 14H3.5A1.5 1.5 0 0 1 2 12.5V11"/><circle cx="8" cy="8" r="2.2"/>',
  unwantedFiles: '<path d="M3.5 1.8h6L13 5.3v8.9H3.5Z"/><path d="M9.5 1.8v3.5H13"/><path d="M8.2 7.2v5M6.3 10.4l1.9 1.9 1.9-1.9"/>',
  xcodeJunk: '<path d="m9.3 6.7 4.2 4.2a1.3 1.3 0 0 1-1.8 1.8L7.5 8.5"/><path d="M2.2 6.2 6.4 2a3 3 0 0 1 2.9 1.2l.8.8-1.5 1.5L10 6.8 8.6 8.2 7.4 7 5.9 8.5Z"/>',
  history: '<path d="M2.5 8a5.5 5.5 0 1 0 1.6-3.9L2.5 5.6"/><path d="M2.5 2.5v3.1h3.1"/><path d="M8 5v3.2l2.2 1.4"/>',
  settings: '<circle cx="8" cy="8" r="2"/><path d="M8 1.5v1.7M8 12.8v1.7M14.5 8h-1.7M3.2 8H1.5M12.6 3.4l-1.2 1.2M4.6 11.4l-1.2 1.2M12.6 12.6l-1.2-1.2M4.6 4.6 3.4 3.4"/>',
  search: '<circle cx="7" cy="7" r="4.5"/><path d="m10.4 10.4 3.4 3.4"/>',
  chevron: '<path d="m6 4 4 4-4 4"/>',
  chevronDown: '<path d="m4 6 4 4 4-4"/>',
  check: '<path d="m3.5 8.5 3 3 6-7"/>',
  close: '<path d="m4 4 8 8M12 4l-8 8"/>',
  trash: '<path d="M2.8 4.2h10.4M6.2 4.2V2.6h3.6v1.6"/><path d="M4 4.2l.7 9.2h6.6l.7-9.2"/><path d="M6.7 6.8v4.2M9.3 6.8v4.2"/>',
  reveal: '<circle cx="7" cy="7" r="4.5"/><path d="m10.4 10.4 3.4 3.4M7 5v4M5 7h4"/>',
  folder: '<path d="M1.8 4.2a1.2 1.2 0 0 1 1.2-1.2h3l1.5 1.6H13a1.2 1.2 0 0 1 1.2 1.2v6.4a1.2 1.2 0 0 1-1.2 1.2H3a1.2 1.2 0 0 1-1.2-1.2Z"/>',
  warning: '<path d="M8 2.2 14.2 13H1.8Z"/><path d="M8 6.5v3"/><circle cx="8" cy="11.2" r=".2" fill="currentColor"/>',
  lock: '<rect x="3" y="7" width="10" height="7" rx="1.6"/><path d="M5.2 7V5a2.8 2.8 0 0 1 5.6 0v2"/>',
  shield: '<path d="M8 1.8 13 3.6v4c0 3.2-2.2 5.4-5 6.6-2.8-1.2-5-3.4-5-6.6v-4Z"/><path d="m5.8 8 1.6 1.6 2.9-3"/>',
  refresh: '<path d="M13.5 8a5.5 5.5 0 0 1-9.6 3.6M2.5 8a5.5 5.5 0 0 1 9.6-3.6"/><path d="M12.6 1.8v2.8H9.8M3.4 14.2v-2.8h2.8"/>',
  drop: '<path d="M8 2v7.5M5 6.6 8 9.6l3-3"/><path d="M2.5 10.5v1.8A1.7 1.7 0 0 0 4.2 14h7.6a1.7 1.7 0 0 0 1.7-1.7v-1.8"/>',
  sort: '<path d="M4.5 2.5v11M2.5 11.5l2 2 2-2M11.5 13.5v-11M9.5 4.5l2-2 2 2"/>',
  power: '<path d="M8 2v5.5"/><path d="M4.6 4.3a5 5 0 1 0 6.8 0"/>',
  sparkle: '<path d="M8 2.2c.4 2.9 1.9 4.4 4.8 4.8-2.9.4-4.4 1.9-4.8 4.8-.4-2.9-1.9-4.4-4.8-4.8 2.9-.4 4.4-1.9 4.8-4.8Z"/>',
};

export function icon(name, size) { return svg(P[name] || P.apps, size); }
