#!/usr/bin/env bash
# Builds every part in order. Needs: go, rust, zig, tsc, wasm-bindgen 0.2.130.
set -euo pipefail
cd "$(dirname "$0")"

zig=${ZIG:-zig}
cargo build --quiet --profile wasm --target wasm32-unknown-unknown -p client
wasm-bindgen --target web --no-typescript --out-dir static target/wasm32-unknown-unknown/wasm/client.wasm
# Optional: halves the size of the client when binaryen is installed.
if command -v wasm-opt >/dev/null; then wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-reference-types --enable-multivalue --enable-sign-ext --enable-mutable-globals static/client_bg.wasm -o static/client_bg.wasm; fi
$zig build-exe ripple/ripple.zig -target wasm32-freestanding -O ReleaseSmall -fno-entry -rdynamic -femit-bin=static/ripple.wasm
tsc -p web
cargo run --quiet --release -p kit
CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o portfolio .
rm -rf dist && ./portfolio -export dist
echo "Done. Run ./portfolio, or upload the dist folder to any static host."
