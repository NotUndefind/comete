<p align="center">
  <img src="apps/desktop/src-tauri/icons/128x128@2x.png" width="128" alt="Icône de Comète">
</p>

<h1 align="center">Comète</h1>

<p align="center">
  Désinstalleur et nettoyeur pour macOS, écrit en Rust.<br>
  Supprime une app <strong>et tout ce qu'elle laisse derrière elle</strong>.
</p>

<p align="center">
  <img src="docs/screenshots/readme/01-desinstaller.png" width="820" alt="Désinstaller une app avec ses fichiers restants">
</p>

## Fonctionnalités

- **Désinstallation complète** : l'app et ses fichiers restants (Application Support, caches, préférences, conteneurs, journaux, agents de lancement, reçus…), classés par type.
- **Détection des apps ouvertes** : Comète propose de les quitter avant de les supprimer.
- **Corbeille ou suppression définitive**, au choix à chaque fois.
- **Droits administrateur** : les fichiers système (`/Library`…) sont repérés et supprimés avec ton mot de passe.
- **Glisser-déposer** d'un `.app` pour le désinstaller.
- **Watcher** : quand tu mets une app à la corbeille dans le Finder, Comète s'ouvre et propose de supprimer ses restes.
- **Stockage** : la place occupée sur le disque, catégorie par catégorie (Applications, Documents, Téléchargements, données des apps, caches…), avec les plus gros éléments de chacune.
- **ToolKit**, 7 outils de nettoyage :

  | Outil | Ce qu'il trouve |
  |---|---|
  | Apps inutilisées | Apps jamais ou rarement ouvertes |
  | Restes d'apps | Fichiers d'apps déjà supprimées |
  | Caches | `~/Library/Caches` (les caches Apple ne sont jamais cochés d'office) |
  | Journaux | Logs et rapports de plantage |
  | Navigateurs | Caches de Safari, Chrome, Firefox, Edge, Opera, Brave, Arc (jamais les cookies ni l'historique) |
  | Fichiers d'installation | `.dmg`, `.pkg`, `.xip` oubliés |
  | Fichiers volumineux | Gros fichiers, filtrés par type et par date |

- **Historique** de tout ce qui a été supprimé, et l'espace libéré.
- **Thème clair et sombre**, vue simple ou partagée.

<table>
  <tr>
    <td><img src="docs/screenshots/readme/02-toolkit-caches.png" alt="Outil Caches du ToolKit"></td>
    <td><img src="docs/screenshots/readme/03-watcher.png" alt="Restes d'une app mise à la corbeille, détectée par le Watcher"></td>
  </tr>
  <tr>
    <td align="center">ToolKit : caches</td>
    <td align="center">Watcher : app mise à la corbeille</td>
  </tr>
</table>

<p align="center">
  <img src="docs/screenshots/readme/05-stockage.png" width="820" alt="Vue Stockage : répartition de l'espace disque">
</p>

<p align="center">
  <img src="docs/screenshots/readme/04-historique.png" width="620" alt="Historique des suppressions">
</p>

## Installation

1. Télécharge le `.dmg`, ouvre-le et glisse **Comète** dans Applications.
2. L'app n'est pas signée : la première fois, fais **clic droit → Ouvrir**.
3. Donne-lui l'**Accès complet au disque** (Réglages Système → Confidentialité et sécurité). Sans cet accès, macOS cache une partie des fichiers restants.

## Compiler

Il faut Rust (stable), Node.js et les outils en ligne de commande de Xcode.

```bash
./script/build.sh
# → target/release/bundle/macos/Comète.app
# → target/release/bundle/dmg/Comète_<version>_aarch64.dmg
```

En développement :

```bash
cd apps/desktop && npm install && npx tauri dev
```

## Tests

```bash
cargo test --workspace
# Test de bout en bout sur le vrai disque, avec une fausse app créée pour l'occasion :
cargo test -p comete-core --test e2e_real_disk -- --ignored --nocapture
```

## Structure

```
crates/core/         Logique métier en Rust : apps, restes, ToolKit, suppression, historique
apps/desktop/        App Tauri 2 : commandes Rust (src-tauri/) et interface HTML/CSS/JS (ui/)
apps/watcher/        Agent en arrière-plan qui surveille ~/.Trash
docs/contract.md     Contrat entre l'interface et les commandes Rust
script/              Build et génération des icônes
```

L'interface s'ouvre aussi dans un navigateur, avec des données factices :
`python3 -m http.server -d apps/desktop/ui` puis http://localhost:8000.

## Licence

MIT
