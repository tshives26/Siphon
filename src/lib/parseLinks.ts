// Pulls every http and https address out of a block of text.
// The Rust core does the same job for real; this copy powers the
// browser preview and gives instant feedback while typing.

const STOP = /[\s"'<>`\u0000-\u001f]/;
const TRAILING = /[.,;:!?)\]}'"]+$/;

export interface Parsed {
  links: string[];
  duplicates: number;
  invalid: number;
}

export function parseLinks(text: string, csv = false): Parsed {
  const seen = new Set<string>();
  const links: string[] = [];
  let duplicates = 0;
  let invalid = 0;
  const re = /https?:\/\//gi;
  let m: RegExpExecArray | null;
  while ((m = re.exec(text))) {
    let end = m.index;
    while (end < text.length) {
      const ch = text[end];
      if (STOP.test(ch)) break;
      if (csv && (ch === ',' || ch === ';')) break;
      end++;
    }
    re.lastIndex = Math.max(end, m.index + 1);
    let raw = text.slice(m.index, end).replace(TRAILING, '');
    // Keep a closing bracket that belongs to the address, as in Wikipedia links.
    const cut = text.slice(m.index + raw.length, end);
    if (cut.startsWith(')') && raw.split('(').length > raw.split(')').length) raw += ')';
    let url: URL;
    try {
      url = new URL(raw);
    } catch {
      invalid++;
      continue;
    }
    if ((url.protocol !== 'http:' && url.protocol !== 'https:') || !url.hostname) {
      invalid++;
      continue;
    }
    const key = url.href;
    if (seen.has(key)) {
      duplicates++;
      continue;
    }
    seen.add(key);
    links.push(key);
  }
  return { links, duplicates, invalid };
}

export function hasLinks(text: string): boolean {
  return /https?:\/\/\S/i.test(text);
}

export function describeAdd(r: { added: number; duplicates: number; invalid: number }): string {
  const parts: string[] = [];
  parts.push(r.added ? `${r.added.toLocaleString('en-US')} added` : 'Nothing added');
  if (r.duplicates) parts.push(`${r.duplicates.toLocaleString('en-US')} ${r.duplicates === 1 ? 'duplicate' : 'duplicates'} skipped`);
  if (r.invalid) parts.push(`${r.invalid.toLocaleString('en-US')} not usable`);
  if (!r.added && !r.duplicates && !r.invalid) return 'No links found';
  return parts.join(', ');
}
