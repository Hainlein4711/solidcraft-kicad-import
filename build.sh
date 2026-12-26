#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs kicad-import.zip (without tests).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/kicad_import.wasm -o kicad-import/kicad-import.wasm
"$CLI" plugin check kicad-import
"$CLI" plugin test kicad-import --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs kicad-import
rm -f kicad-import.zip
(cd kicad-import && zip -rq ../kicad-import.zip plugin.json kicad-import.wasm icons)
echo "done: kicad-import.zip"
