#!/bin/sh
set -eu

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
fi

export NEXT_PUBLIC_EMAILJS_SERVICE_ID="${NEXT_PUBLIC_EMAILJS_SERVICE_ID:-${VITE_EMAILJS_SERVICE_ID:-}}"
export NEXT_PUBLIC_EMAILJS_TEMPLATE_ID="${NEXT_PUBLIC_EMAILJS_TEMPLATE_ID:-${VITE_EMAILJS_TEMPLATE_ID:-}}"
export NEXT_PUBLIC_EMAILJS_PUBLIC_KEY="${NEXT_PUBLIC_EMAILJS_PUBLIC_KEY:-${VITE_EMAILJS_PUBLIC_KEY:-}}"

cargo build --manifest-path rust/Cargo.toml --release --locked -p portfolio-server
./rust/target/release/portfolio-server --export-vercel .vercel/rust-export
mkdir -p site-output
cp -R .vercel/rust-export/static/. site-output/
