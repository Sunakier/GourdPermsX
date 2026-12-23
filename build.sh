#!/usr/bin/env bash
set -euo pipefail

cargo build --locked --release

artifact="target/wasm32-wasip3/release/GourdPermsX.wasm"
if [[ -n "${PUMPKIN_PLUGINS_DIR:-}" ]]; then
    mkdir -p "$PUMPKIN_PLUGINS_DIR"
    cp "$artifact" "$PUMPKIN_PLUGINS_DIR/GourdPermsX.wasm"
else
    printf 'Built %s\n' "$artifact"
fi
