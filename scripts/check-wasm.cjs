const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const root = path.resolve(__dirname, '..');
const dirs = ['rust/portfolio-core/src', 'rust/portfolio-wasm/src'];
const files = [
  'rust/Cargo.toml', 'rust/Cargo.lock', 'rust/portfolio-core/Cargo.toml',
  'rust/portfolio-wasm/Cargo.toml', 'rust/portfolio-server/assets/pkg/portfolio_wasm.js',
  'rust/portfolio-server/assets/pkg/portfolio_wasm_bg.wasm',
  ...dirs.flatMap(dir => fs.readdirSync(path.join(root, dir)).filter(f => f.endsWith('.rs')).map(f => `${dir}/${f}`)),
].sort();
const digest = crypto.createHash('sha256');
for (const file of files) {
  digest.update(file + '\0');
  const bytes = fs.readFileSync(path.join(root, file));
  // Git may check out text files with CRLF on Windows.
  digest.update(file.endsWith('.wasm') ? bytes : Buffer.from(bytes.toString('utf8').replace(/\r\n/g, '\n')));
  digest.update('\0');
}
const value = digest.digest('hex') + '\n';
const manifest = path.join(root, 'rust/portfolio-server/assets/pkg/wasm.sha256');
if (process.argv.includes('--write')) fs.writeFileSync(manifest, value);
else if (!fs.existsSync(manifest) || fs.readFileSync(manifest, 'utf8').trim() !== value.trim()) {
  console.error('WASM sources or bundle changed. Run sh scripts/wasm.sh and commit its output.');
  process.exitCode = 1;
} else console.log('WASM bundle fingerprint matches.');
