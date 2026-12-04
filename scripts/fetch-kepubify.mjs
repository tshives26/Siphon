// Downloads the kepubify helper programs into src-tauri/binaries with the
// names Tauri expects. Run with: pnpm kepubify
// kepubify is by Patrick Gaskin, MIT licence: https://github.com/pgaskin/kepubify

import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const VERSION = 'v4.0.4';
const BASE = `https://github.com/pgaskin/kepubify/releases/download/${VERSION}`;
const FILES = [
  ['kepubify-windows-64bit.exe', 'kepubify-x86_64-pc-windows-msvc.exe'],
  ['kepubify-darwin-arm64', 'kepubify-aarch64-apple-darwin'],
  ['kepubify-darwin-64bit', 'kepubify-x86_64-apple-darwin'],
];

const dir = join(dirname(fileURLToPath(import.meta.url)), '..', 'src-tauri', 'binaries');
mkdirSync(dir, { recursive: true });

for (const [asset, name] of FILES) {
  const out = join(dir, name);
  if (existsSync(out) && statSync(out).size > 1_000_000) {
    console.log(`have ${name}`);
    continue;
  }
  const res = await fetch(`${BASE}/${asset}`);
  if (!res.ok) throw new Error(`${asset}: ${res.status} ${res.statusText}`);
  writeFileSync(out, Buffer.from(await res.arrayBuffer()));
  if (!name.endsWith('.exe')) chmodSync(out, 0o755);
  console.log(`got  ${name}`);
}

// A universal Mac build needs one helper holding both chip types.
if (process.platform === 'darwin') {
  const out = join(dir, 'kepubify-universal-apple-darwin');
  execFileSync('lipo', ['-create', '-output', out, join(dir, 'kepubify-aarch64-apple-darwin'), join(dir, 'kepubify-x86_64-apple-darwin')]);
  chmodSync(out, 0o755);
  console.log('made kepubify-universal-apple-darwin');
}
