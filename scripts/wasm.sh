#!/bin/sh
set -eu
cd "$(dirname "$0")/../rust"
version=$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/"/, "", $3); print $3; exit}' Cargo.lock)
installed=$(wasm-bindgen --version | awk '{print $2}')
if [ "$version" != "$installed" ]; then
  echo "wasm-bindgen $version required; found $installed" >&2
  exit 1
fi
cargo build --release --locked -p portfolio-wasm --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/portfolio_wasm.wasm --target web --out-dir portfolio-server/assets/pkg --out-name portfolio_wasm --no-typescript
node ../scripts/check-wasm.cjs --write
