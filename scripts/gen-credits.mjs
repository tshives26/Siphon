// Builds the third-party credits list shown in the About dialog.
// Reads the interface libraries from node_modules and the Rust libraries
// from `cargo metadata`. Runs before every build.

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, 'src', 'assets', 'credits.json');
const credits = new Map();
const add = (name, version, license) => {
  if (name === 'siphon') return;
  credits.set(name, { name, version, license: license || 'See project' });
};

// Interface libraries that ship inside the app.
const pkg = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
for (const name of Object.keys(pkg.dependencies ?? {})) {
  const file = join(root, 'node_modules', name, 'package.json');
  if (!existsSync(file)) continue;
  const p = JSON.parse(readFileSync(file, 'utf8'));
  add(p.name, p.version, typeof p.license === 'string' ? p.license : p.license?.type);
}

// Rust libraries.
try {
  const raw = execFileSync('cargo', ['metadata', '--format-version', '1', '--manifest-path', join(root, 'src-tauri', 'Cargo.toml')], {
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'ignore'],
  });
  for (const p of JSON.parse(raw).packages) add(p.name, p.version, p.license);
} catch {
  if (existsSync(out)) {
    console.warn('credits: cargo not available, keeping the existing list');
    process.exit(0);
  }
  console.warn('credits: cargo not available, Rust libraries left out');
}

const list = [...credits.values()].sort((a, b) => a.name.localeCompare(b.name));
writeFileSync(out, JSON.stringify(list, null, 1) + '\n');
console.log(`credits: ${list.length} libraries`);
