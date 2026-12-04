import { create } from 'zustand';
import { api } from '../lib/api';
import { describeAdd } from '../lib/parseLinks';
import type { AddResult, BatchSummary, Filter, Item, ItemState, Progress } from '../lib/types';

export interface Counts {
  all: number;
  active: number;
  queued: number;
  done: number;
  attention: number;
  paused: number;
  waiting: number;
}

interface QueueState {
  loaded: boolean;
  order: number[];
  byId: Record<number, Item>;
  /** Ids shown under the current filter. */
  visible: number[];
  /** One letter per file, in queue order, for the file map. */
  mapSig: string;
  counts: Counts;
  nextUpId: number | null;
  filter: Filter;
  summary: BatchSummary;
  toast: string | null;
  setFilter(f: Filter): void;
  say(message: string): void;
  reload(): Promise<void>;
  addText(text: string): Promise<void>;
  importList(): Promise<void>;
  report(r: AddResult): void;
}

const inFilter = (state: ItemState, f: Filter) =>
  f === 'all' ||
  (f === 'active' && (state === 'downloading' || state === 'converting')) ||
  (f === 'queued' && (state === 'queued' || state === 'paused')) ||
  (f === 'done' && state === 'done') ||
  (f === 'attention' && state === 'failed');

const SIG: Record<ItemState, string> = {
  done: 'd',
  downloading: 'a',
  converting: 'a',
  queued: 'q',
  paused: 'q',
  failed: 'f',
  cancelled: 'q',
};

function derive(order: number[], byId: Record<number, Item>, filter: Filter) {
  const counts: Counts = { all: order.length, active: 0, queued: 0, done: 0, attention: 0, paused: 0, waiting: 0 };
  const visible: number[] = [];
  let mapSig = '';
  let nextUpId: number | null = null;
  for (const id of order) {
    const s = byId[id].state;
    if (s === 'downloading' || s === 'converting') counts.active++;
    else if (s === 'queued' || s === 'paused') {
      counts.queued++;
      if (s === 'paused') counts.paused++;
      else {
        counts.waiting++;
        if (nextUpId === null) nextUpId = id;
      }
    } else if (s === 'done') counts.done++;
    else if (s === 'failed') counts.attention++;
    if (inFilter(s, filter)) visible.push(id);
    mapSig += SIG[s];
  }
  return { counts, visible, mapSig, nextUpId };
}

let toastTimer: ReturnType<typeof setTimeout> | undefined;

export const useQueue = create<QueueState>((set, get) => ({
  loaded: false,
  order: [],
  byId: {},
  visible: [],
  mapSig: '',
  counts: { all: 0, active: 0, queued: 0, done: 0, attention: 0, paused: 0, waiting: 0 },
  nextUpId: null,
  filter: 'all',
  summary: { speed: 0, eta: null },
  toast: null,

  setFilter(filter) {
    const s = get();
    set({ filter, ...derive(s.order, s.byId, filter) });
  },

  say(message) {
    clearTimeout(toastTimer);
    set({ toast: message });
    toastTimer = setTimeout(() => set({ toast: null }), 4000);
  },

  async reload() {
    const items = await (await api()).getQueue();
    const byId: Record<number, Item> = {};
    const order: number[] = [];
    for (const it of items) {
      byId[it.id] = it;
      order.push(it.id);
    }
    set({ loaded: true, order, byId, ...derive(order, byId, get().filter) });
  },

  report(r) {
    get().say(describeAdd(r));
  },

  async addText(text) {
    try {
      get().report(await (await api()).addLinks(text));
    } catch (e) {
      get().say(String(e));
    }
  },

  async importList() {
    try {
      const r = await (await api()).importList();
      if (r) get().report(r);
    } catch (e) {
      get().say(String(e));
    }
  },
}));

// Progress arrives several times a second per file. Collect it and apply
// it once per frame so the list stays smooth.
const pending = new Map<number, Progress>();
let frame = 0;

function flush() {
  frame = 0;
  if (!pending.size) return;
  const s = useQueue.getState();
  const byId = { ...s.byId };
  for (const [id, p] of pending) {
    const it = byId[id];
    if (it && it.state === 'downloading') byId[id] = { ...it, ...p, note: null };
  }
  pending.clear();
  useQueue.setState({ byId });
}

export async function connectQueue(): Promise<() => void> {
  const b = await api();
  const offs = await Promise.all([
    b.listen<Progress>('item_progress', (p) => {
      pending.set(p.id, p);
      if (!frame) frame = requestAnimationFrame(flush);
    }),
    b.listen<Item>('item_state_changed', (it) => {
      const s = useQueue.getState();
      if (!s.byId[it.id]) return;
      pending.delete(it.id);
      const byId = { ...s.byId, [it.id]: it };
      useQueue.setState({ byId, ...derive(s.order, byId, s.filter) });
    }),
    b.listen<BatchSummary>('batch_summary', (summary) => useQueue.setState({ summary })),
    b.listen<null>('queue_changed', () => void useQueue.getState().reload()),
    b.listen<string>('notice', (m) => useQueue.getState().say(m)),
  ]);
  await useQueue.getState().reload();
  return () => offs.forEach((off) => off());
}
