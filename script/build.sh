#!/usr/bin/env bash
# Compile Comète (.app + .dmg) avec le Watcher embarqué.
set -euo pipefail
cd "$(dirname "$0")/.."
TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
cargo build --release -p comete-watcher
mkdir -p apps/desktop/src-tauri/binaries
install -m 755 target/release/comete-watcher "apps/desktop/src-tauri/binaries/comete-watcher-$TRIPLE"
cd apps/desktop
npm install --silent
npx tauri build "$@"
echo "→ target/release/bundle/macos/Comète.app"
