// A pretend engine for the browser preview. It keeps a queue in memory and
// moves fake bytes so every state of the interface can be seen.
// Add ?empty to the address to start with nothing in the queue.

import type { Backend, Unlisten } from './api';
import type { AddResult, Item, ItemState, Settings } from './types';
import { parseLinks } from './parseLinks';

type Cb = (payload: unknown) => void;
const listeners = new Map<string, Set<Cb>>();
const emit = (event: string, payload: unknown) => listeners.get(event)?.forEach((cb) => cb(payload));

let nextId = 1;
let items: Item[] = [];
let settings: Settings = {
  download_dir: 'C:\\Users\\you\\Downloads\\Siphon',
  max_concurrent: 3,
  speed_limit_kbps: 0,
  retries: 3,
  on_conflict: 'rename',
  convert_epub: true,
  theme: 'auto',
  notify_on_complete: true,
  resume_on_launch: false,
  check_updates: true,
};
try {
  const saved = localStorage.getItem('siphon-mock-settings');
  if (saved) settings = { ...settings, ...JSON.parse(saved) };
} catch {
  /* ignore */
}

const MB = 1024 * 1024;

function make(url: string, over: Partial<Item> = {}): Item {
  const u = new URL(url);
  const name = decodeURIComponent(u.pathname.split('/').pop() || '') || null;
  return {
    id: nextId++,
    url,
    source_host: u.hostname,
    file_name: name,
    dest_path: name ? `${settings.download_dir}\\${name}` : null,
    state: 'queued',
    bytes_total: Math.round((0.4 + Math.random() * 60) * MB),
    bytes_done: 0,
    attempts: 0,
    error: null,
    converted: false,
    position: nextId,
    speed: 0,
    eta: null,
    note: null,
    ...over,
  };
}

function seed() {
  const hosts = ['files.example.org', 'cdn.archive.net', 'library.example.com', 'downloads.example.io'];
  const kinds = ['pdf', 'zip', 'epub', 'jpg', 'mp4', 'csv', 'docx', 'pdf', 'epub', 'png'];
  const words = ['report', 'archive', 'guide', 'photo', 'lecture', 'export', 'notes', 'manual', 'novel', 'chart'];
  for (let i = 0; i < 120; i++) {
    const k = i % kinds.length;
    const it = make(`https://${hosts[i % hosts.length]}/files/${words[k]}-${String(i + 1).padStart(3, '0')}.${kinds[k]}`);
    if (i < 38) {
      it.state = 'done';
      it.bytes_done = it.bytes_total!;
      if (kinds[k] === 'epub') {
        it.converted = true;
        it.file_name = it.file_name!.replace(/\.epub$/, '.kepub.epub');
      }
    } else if (i === 38) {
      Object.assign(it, { state: 'downloading', file_name: 'annual-report-2026.pdf', bytes_total: 48.2 * MB, bytes_done: 37.6 * MB });
    } else if (i === 39) {
      Object.assign(it, { state: 'downloading', file_name: 'site-archive.zip', bytes_total: 2.4 * 1024 * MB, bytes_done: 0.29 * 1024 * MB });
    } else if (i === 40) {
      Object.assign(it, { state: 'converting', file_name: 'field-guide.epub', bytes_total: 18.6 * MB, bytes_done: 18.6 * MB });
    } else if (i === 41) {
      Object.assign(it, { state: 'paused', file_name: 'lecture-12.mp4', bytes_total: 310 * MB, bytes_done: 120 * MB });
    } else if (i === 42) {
      Object.assign(it, { state: 'failed', file_name: 'missing-chapter.pdf', bytes_total: null, error: 'Link not found', attempts: 1 });
    }
    items.push(it);
  }
}
if (!new URLSearchParams(location.search).has('empty')) seed();

function setState(it: Item, state: ItemState, extra: Partial<Item> = {}) {
  Object.assign(it, { state, speed: 0, eta: null, note: null }, extra);
  emit('item_state_changed', { ...it });
}

let wasBusy = false;
function tick() {
  const running = items.filter((i) => i.state === 'downloading');
  const slots = settings.max_concurrent - running.length;
  for (const it of items.filter((i) => i.state === 'queued').slice(0, Math.max(0, slots))) {
    setState(it, 'downloading');
    running.push(it);
  }
  let total = 0;
  for (const it of running) {
    const cap = settings.speed_limit_kbps ? (settings.speed_limit_kbps * 1024) / running.length : Infinity;
    const speed = Math.min(cap, (1.5 + Math.random() * 4) * MB);
    const size = it.bytes_total ?? 8 * MB;
    it.bytes_done = Math.min(size, it.bytes_done + speed / 4);
    it.speed = speed;
    it.eta = (size - it.bytes_done) / speed;
    total += speed;
    if (it.bytes_done >= size) {
      const epub = settings.convert_epub && /\.epub$/i.test(it.file_name ?? '') && !/\.kepub\.epub$/i.test(it.file_name ?? '');
      if (epub) {
        setState(it, 'converting');
        setTimeout(() => {
          if (it.state === 'converting')
            setState(it, 'done', { converted: true, file_name: it.file_name!.replace(/\.epub$/i, '.kepub.epub') });
        }, 1800);
      } else setState(it, 'done');
    } else {
      emit('item_progress', { id: it.id, bytes_done: it.bytes_done, bytes_total: it.bytes_total, speed: it.speed, eta: it.eta });
    }
  }
  const left = items
    .filter((i) => i.state === 'queued' || i.state === 'downloading')
    .reduce((n, i) => n + ((i.bytes_total ?? 8 * MB) - i.bytes_done), 0);
  const busy = running.length > 0;
  if (busy || wasBusy) emit('batch_summary', { speed: total, eta: total > 0 ? left / total : null });
  wasBusy = busy;
}
setInterval(tick, 250);

const find = (id: number) => items.find((i) => i.id === id);
const changed = () => emit('queue_changed', null);

function add(text: string, csv = false): AddResult {
  const parsed = parseLinks(text, csv);
  const have = new Set(items.map((i) => i.url));
  let added = 0;
  let duplicates = parsed.duplicates;
  for (const url of parsed.links) {
    if (have.has(url)) {
      duplicates++;
      continue;
    }
    items.push(make(url));
    added++;
  }
  if (added) changed();
  return { added, duplicates, invalid: parsed.invalid };
}

function pickFile(): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.txt,.csv';
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.addEventListener('cancel', () => resolve(null));
    input.click();
  });
}

export const mockBackend: Backend = {
  async info() {
    return { version: '0.1.0', mac: new URLSearchParams(location.search).has('mac'), tauri: false };
  },
  async getQueue() {
    return items.map((i) => ({ ...i }));
  },
  async addLinks(text) {
    return add(text);
  },
  async importList() {
    const file = await pickFile();
    if (!file) return null;
    return add(await file.text(), /\.csv$/i.test(file.name));
  },
  async pause(id) {
    const it = find(id);
    if (it && (it.state === 'downloading' || it.state === 'queued')) setState(it, 'paused');
  },
  async resume(id) {
    const it = find(id);
    if (it && it.state === 'paused') setState(it, 'queued');
  },
  async cancel(id) {
    items = items.filter((i) => i.id !== id);
    changed();
  },
  async retry(id) {
    const it = find(id);
    if (it && it.state === 'failed') setState(it, 'queued', { error: null, attempts: 0, bytes_total: 6 * MB });
  },
  async pauseAll() {
    items.forEach((it) => (it.state === 'downloading' || it.state === 'queued') && setState(it, 'paused'));
  },
  async resumeAll() {
    items.forEach((it) => it.state === 'paused' && setState(it, 'queued'));
  },
  async retryFailed() {
    items.forEach((it) => it.state === 'failed' && setState(it, 'queued', { error: null, attempts: 0, bytes_total: 6 * MB }));
  },
  async cancelAll() {
    items = items.filter((i) => i.state === 'done');
    changed();
  },
  async clearCompleted() {
    items = items.filter((i) => i.state !== 'done');
    changed();
  },
  async getSettings() {
    return { ...settings };
  },
  async setSettings(s) {
    settings = { ...s };
    try {
      localStorage.setItem('siphon-mock-settings', JSON.stringify(settings));
    } catch {
      /* ignore */
    }
    return { ...settings };
  },
  async pickFolder() {
    return null;
  },
  async revealInFolder() {},
  async openDownloadFolder() {},
  async openUrl(url) {
    window.open(url, '_blank', 'noopener');
  },
  async listen<T>(event: string, cb: (payload: T) => void): Promise<Unlisten> {
    if (!listeners.has(event)) listeners.set(event, new Set());
    listeners.get(event)!.add(cb as Cb);
    return () => listeners.get(event)?.delete(cb as Cb);
  },
  async onDrop(onResult, onHover) {
    const over = (e: DragEvent) => {
      e.preventDefault();
      onHover(true);
    };
    const leave = (e: DragEvent) => {
      if (!e.relatedTarget) onHover(false);
    };
    const drop = async (e: DragEvent) => {
      e.preventDefault();
      onHover(false);
      const total: AddResult = { added: 0, duplicates: 0, invalid: 0 };
      for (const f of Array.from(e.dataTransfer?.files ?? [])) {
        if (!/\.(txt|csv)$/i.test(f.name)) continue;
        const r = add(await f.text(), /\.csv$/i.test(f.name));
        total.added += r.added;
        total.duplicates += r.duplicates;
        total.invalid += r.invalid;
      }
      onResult(total);
    };
    window.addEventListener('dragover', over);
    window.addEventListener('dragleave', leave);
    window.addEventListener('drop', drop);
    return () => {
      window.removeEventListener('dragover', over);
      window.removeEventListener('dragleave', leave);
      window.removeEventListener('drop', drop);
    };
  },
  async windowAction() {},
};
