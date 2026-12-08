# Development

The Rust implementation lives in `rust/`. The original Next.js application is
preserved in `nextjs/`. Rust embeds the shared images from `nextjs/public/` and
`nextjs/src/assets/`, so keep both directories when building it.

## Rust

Run `cargo test --workspace --locked` from `rust/`. Run the local server with
`cargo run --release -p portfolio-server` from the same directory.

After editing `rust/portfolio-wasm`, regenerate the browser bundle before
committing. Install the `wasm32-unknown-unknown` target and the `wasm-bindgen`
CLI matching the version in `rust/Cargo.lock`, then run from `rust/`:

```sh
cargo build --release --locked -p portfolio-wasm --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/portfolio_wasm.wasm --target web --out-dir portfolio-server/assets/pkg --out-name portfolio_wasm --no-typescript
```

Vercel builds the Rust server and exports static HTML and the committed WASM
bundle via `scripts/build-rust-vercel.sh`. Its EmailJS variables can use the
existing `VITE_EMAILJS_*` names or the `NEXT_PUBLIC_EMAILJS_*` names. A Git
deployment uses the committed files, so the bundle must be regenerated when
the WASM source changes.

## Next.js

From `nextjs/`, run `npm ci`, then `npm run dev`, `npm run build`, or
`npm run lint`. Put local Next.js environment settings in `nextjs/.env.local`;
environment files are ignored by Git.
