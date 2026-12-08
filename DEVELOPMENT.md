# Development

The Rust implementation lives in `rust/`. The original Next.js application is
preserved in `nextjs/`. Rust embeds the shared images from `nextjs/public/` and
`nextjs/src/assets/`, so keep both directories when building it.

## Rust

Run `cargo test --workspace --locked` from `rust/`. Run the local server with
`cargo run --release -p portfolio-server` from the same directory.

After changing the WASM or shared core code, regenerate the browser bundle.
Install the `wasm32-unknown-unknown` target and the `wasm-bindgen` CLI matching
the version in `rust/Cargo.lock`, then run from the repository root (use Git
Bash on Windows):

```sh
sh scripts/wasm.sh
node scripts/check-wasm.cjs
```

Vercel builds the Rust server and exports static HTML and the committed WASM
bundle via `scripts/build-rust-vercel.sh`. Its EmailJS variables can use the
existing `VITE_EMAILJS_*` names or the `NEXT_PUBLIC_EMAILJS_*` names. A Git
deployment uses the committed files, so the bundle must be regenerated when
the WASM source changes. The fingerprint check also detects changes to shared
core code, the lockfile, or the generated bundle. It detects stale files but
does not independently prove that a bundle was built from those sources.

## Browser checks

Build the release server, then run:

```sh
cd qa
npm ci
npx playwright install chromium
npm test
```

The tests use a local server and mock contact requests; they do not send email.
They cover desktop and mobile layout, the mobile menu, accessibility rules,
keyboard focus and Escape, reduced motion, and contact success and failure.
Run them after changing website behavior.

## Automation and monitoring

GitHub Actions checks Rust, the preserved Next.js build, the WASM fingerprint,
and browser behavior on pushes and pull requests. Scheduled checks test site
availability and the generated profile graphics every six hours. Weekly jobs
save mobile and desktop Lighthouse reports as workflow artifacts and audit
dependencies. Dependabot proposes dependency updates separately.

These checks are not a real-time uptime service. Failed scheduled runs appear
in GitHub Actions; ensure GitHub Actions failure notifications are enabled in
your GitHub notification settings. Check the Vercel deployment dashboard for
build failures. Production form delivery still requires a real end-to-end
email test, because automated browser checks mock the email service.

Edit projects, skills, experience, and certifications in
`rust/portfolio-core/src/data.rs`, then run `node scripts/content.cjs` from the
repository root. Commit the generated JSON and image imports with the change.
The preserved Next.js app consumes those generated files without needing Rust
at runtime. `node scripts/content.cjs --check` detects stale generated content.

## Next.js

From `nextjs/`, run `npm ci`, then `npm run dev`, `npm run build`, or
`npm run lint`. Put local Next.js environment settings in `nextjs/.env.local`;
environment files are ignored by Git.
