#!/usr/bin/env bash
# Builds the browser game into dist/.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build -p rpg-app --target wasm32-unknown-unknown --profile web --locked
rm -rf dist && mkdir dist
cp -r web/. dist/
wasm-bindgen --target web --no-typescript --remove-name-section --out-name game --out-dir dist \
  target/wasm32-unknown-unknown/web/rpg_app.wasm

drawings=$(cd dist && find ui -type f ! -name "*.txt" ! -path "ui/land/*" ! -path "ui/places/*" | sort | sed 's/.*/"&",/' | tr '\n' ' ')

# The loading bar compares what has arrived with the full size.
sed -i "s/__GAME_SIZE__/$(wc -c < dist/game_bg.wasm)/; s|__DRAWINGS__|$drawings|" dist/main.js

# The offline copy is replaced exactly when a file has changed.
version=$(cd dist && find . -type f ! -name sw.js -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-12)
places=$(cd dist && cat ui/land/* ui/places/* music/* | sha256sum | cut -c1-12)
sed "s/__VERSION__/$version/; s/__PLACES__/$places/; s|__DRAWINGS__|$drawings|" web/sw.js > dist/sw.js
echo "dist/ ready, version $version, $(gzip -c dist/game_bg.wasm | wc -c | awk '{printf "%.1f MB", $1 / 1e6}') to download"
