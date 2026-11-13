# Contrat UI ↔ Rust (commandes Tauri)

Le frontend appelle `window.__TAURI__.core.invoke(name, args)`.
Les types JSON sont ceux de `crates/core/src/model.rs` (camelCase).
Les arguments sont en camelCase côté JS.

| Commande | Arguments | Retour |
|---|---|---|
| `get_settings` | – | `Settings` |
| `set_settings` | `{ settings }` | `Settings` |
| `list_apps` | – | `App[]` (avec `lastUsed`) |
| `app_icon` | `{ iconPath }` | `string \| null` (data URL PNG 128px) |
| `inspect_app` | `{ path }` | `App` (pour un .app glissé-déposé) |
| `find_leftovers` | `{ appPath }` | `Leftover[]` |
| `running_pids` | `{ appPath }` | `number[]` |
| `quit_app` | `{ appPath, bundleId }` | `boolean` |
| `uninstall` | `{ appPath, name, bundleId, leftovers: string[], mode }` | `RemoveReport` (supprime le .app + restes cochés, écrit l'historique) |
| `scan_tool` | `{ tool }` (`Tool`) | `ScanItem[]` |
| `remove_items` | `{ title, paths: string[], mode }` | `RemoveReport` (écrit l'historique) |
| `remove_with_admin` | `{ paths: string[] }` | `RemoveReport` |
| `history` | – | `HistoryEntry[]` |
| `clear_history` | – | `null` |
| `reveal` | `{ path }` | `null` (Afficher dans le Finder) |
| `disk_access` | – | `boolean` (Accès complet au disque accordé ?) |
| `open_disk_access_settings` | – | `null` |
| `set_watcher` | `{ enabled }` | `boolean` (état effectif) |
| `pending_trashed` | – | `string[]` (apps mises à la corbeille détectées par le Watcher, vidé après lecture) |

Événement émis : `trashed-app` → payload `{ path: string, name: string }`.

Valeurs d'enum : `AppSource` = `appStore|apple|utility|user|other`,
`LeftoverKind` = `supportFiles|caches|preferences|containers|logs|launchAgents|savedState|plugins|receipts|importantFiles|other`,
`Tool` = `unusedApps|remains|caches|logs|browsers|installationFiles|mailDownloads|screenshots|unwantedFiles|xcodeJunk`,
`FileCategory` = `archives|audios|movies|pictures|documents|executables|packages|other`,
`RemoveMode` = `trash|permanent`.
