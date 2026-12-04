#!/usr/bin/env bash
# Compile Void (.app + .dmg) avec le Watcher embarqué.
set -euo pipefail
cd "$(dirname "$0")/.."
TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
cargo build --release -p void-watcher
mkdir -p apps/desktop/src-tauri/binaries
install -m 755 target/release/void-watcher "apps/desktop/src-tauri/binaries/void-watcher-$TRIPLE"
cd apps/desktop
npm install --silent
npx tauri build "$@"
echo "→ target/release/bundle/macos/Void.app"
