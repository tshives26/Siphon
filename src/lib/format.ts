// Sizes, speeds and times as shown in the interface.

const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];

export function formatBytes(n: number | null | undefined): string {
  if (n == null || !isFinite(n) || n < 0) return '';
  let v = n;
  let u = 0;
  while (v >= 1024 && u < UNITS.length - 1) {
    v /= 1024;
    u++;
  }
  if (u === 0) return `${Math.round(v)} B`;
  return `${v >= 100 ? Math.round(v) : v.toFixed(1)} ${UNITS[u]}`;
}

export function formatSpeed(bytesPerSec: number): string {
  if (!bytesPerSec || bytesPerSec <= 0) return '';
  return `${formatBytes(bytesPerSec)}/s`;
}

/** 0:04, 6:32, 1:02:09 */
export function formatClock(secs: number | null | undefined): string {
  if (secs == null || !isFinite(secs) || secs < 0) return '';
  const s = Math.round(secs);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  const pad = (x: number) => String(x).padStart(2, '0');
  return h > 0 ? `${h}:${pad(m)}:${pad(r)}` : `${m}:${pad(r)}`;
}

/** "About 16 min left" */
export function formatEtaWords(secs: number | null | undefined): string {
  if (secs == null || !isFinite(secs) || secs < 0) return '';
  if (secs < 60) return 'Less than a minute left';
  const mins = Math.round(secs / 60);
  if (mins < 60) return `About ${mins} min left`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m ? `About ${h} hr ${m} min left` : `About ${h} hr left`;
}

export function plural(n: number, one: string, many = one + 's'): string {
  return `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`;
}

/** Name to show before the server has told us the real one. */
export function displayName(fileName: string | null, url: string): string {
  if (fileName) return fileName;
  try {
    const u = new URL(url);
    const last = u.pathname.split('/').filter(Boolean).pop();
    if (last) {
      try {
        return decodeURIComponent(last);
      } catch {
        return last;
      }
    }
    return u.hostname;
  } catch {
    return url;
  }
}

/** Capital extension for the type badge. */
export function badgeFor(name: string): string {
  const lower = name.toLowerCase();
  if (lower.endsWith('.kepub.epub')) return 'KEPUB';
  const dot = name.lastIndexOf('.');
  if (dot <= 0 || dot === name.length - 1) return 'FILE';
  const ext = name.slice(dot + 1);
  if (ext.length > 5 || !/^[a-z0-9]+$/i.test(ext)) return 'FILE';
  return ext.toUpperCase();
}
