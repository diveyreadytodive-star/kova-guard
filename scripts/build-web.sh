#!/usr/bin/env bash
# Build kova_rules for the browser and copy it next to the page.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p kova_wasm --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/kova_wasm.wasm web/kova.wasm
echo "web/kova.wasm $(wc -c < web/kova.wasm) bytes"
