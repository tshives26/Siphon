import { useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { api } from '../lib/api';
import { useQueue } from '../store/queue';
import { useSettings } from '../store/settings';
import type { Filter } from '../lib/types';
import { QueueRow } from './QueueRow';

const PILLS: { key: Filter; label: string; count: 'all' | 'active' | 'queued' | 'done' | 'attention' }[] = [
  { key: 'all', label: 'All', count: 'all' },
  { key: 'active', label: 'Active', count: 'active' },
  { key: 'queued', label: 'Queued', count: 'queued' },
  { key: 'done', label: 'Done', count: 'done' },
  { key: 'attention', label: 'Attention', count: 'attention' },
];

const NOTHING: Record<Filter, string> = {
  all: 'Nothing in the queue',
  active: 'Nothing is downloading right now',
  queued: 'Nothing is waiting',
  done: 'Nothing has finished yet',
  attention: 'Nothing needs attention',
};

export function QueueCard() {
  const visible = useQueue((s) => s.visible);
  const counts = useQueue((s) => s.counts);
  const filter = useQueue((s) => s.filter);
  const setFilter = useQueue((s) => s.setFilter);
  const settings = useSettings((s) => s.settings);
  const scroller = useRef<HTMLDivElement>(null);

  const rows = useVirtualizer({
    count: visible.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => 54,
    overscan: 10,
    getItemKey: (i) => visible[i],
  });

  const info = settings
    ? `${settings.max_concurrent} at a time, ${
        settings.speed_limit_kbps > 0
          ? `limit ${settings.speed_limit_kbps >= 1024 ? `${+(settings.speed_limit_kbps / 1024).toFixed(1)} MB/s` : `${settings.speed_limit_kbps} KB/s`}`
          : 'no speed limit'
      }`
    : '';

  return (
    <section className="card queue" aria-label="Queue">
      <div className="strip" role="tablist" aria-label="Filter">
        {PILLS.map((p) => (
          <button key={p.key} role="tab" aria-selected={filter === p.key} className={`pill ${filter === p.key ? 'on' : ''}`} onClick={() => setFilter(p.key)}>
            {p.label} <i>{counts[p.count].toLocaleString('en-US')}</i>
          </button>
        ))}
        <span className="grow" />
        {counts.attention > 0 && (
          <button className="btn quiet small" onClick={() => void api().then((b) => b.retryFailed())}>Retry failed</button>
        )}
        {counts.done > 0 && (
          <button className="btn quiet small" onClick={() => void api().then((b) => b.clearCompleted())}>Clear completed</button>
        )}
        <span className="info">{info}</span>
      </div>
      <div className="rows" ref={scroller}>
        {visible.length === 0 ? (
          <div className="none">{NOTHING[filter]}</div>
        ) : (
          <div style={{ height: rows.getTotalSize(), position: 'relative' }} role="list">
            {rows.getVirtualItems().map((v) => (
              <QueueRow key={v.key} id={visible[v.index]} top={v.start} />
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
