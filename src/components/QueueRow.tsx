import { memo } from 'react';
import { api } from '../lib/api';
import { badgeFor, displayName, formatBytes, formatClock, formatSpeed } from '../lib/format';
import { useQueue } from '../store/queue';
import { Icon } from './Icon';
import { SegmentMeter } from './SegmentMeter';

const call = (fn: (b: Awaited<ReturnType<typeof api>>) => Promise<void>) => () => void api().then(fn);

export const QueueRow = memo(function QueueRow({ id, top }: { id: number; top: number }) {
  const it = useQueue((s) => s.byId[id]);
  const nextUp = useQueue((s) => s.nextUpId === id);
  if (!it) return null;

  const name = displayName(it.file_name, it.url);
  const badge = badgeFor(name);
  const total = it.bytes_total;
  const fraction = total ? it.bytes_done / total : 0;
  const pct = total ? `${Math.floor(fraction * 100)}%` : '';
  const dimmed = it.state === 'queued' || it.state === 'done';
  const size = total != null ? formatBytes(total) : it.bytes_done > 0 ? formatBytes(it.bytes_done) : '';

  let middle: React.ReactNode;
  let action: React.ReactNode = <span />;

  switch (it.state) {
    case 'downloading':
      middle = it.note ? (
        <>
          <SegmentMeter fraction={fraction} />
          <span className="conv" style={{ color: 'var(--mu)' }}>{it.note}</span>
        </>
      ) : (
        <>
          <SegmentMeter fraction={fraction} />
          <span className="pct mono">{pct}</span>
          <span className="spd mono">{formatSpeed(it.speed)}</span>
          <span className="eta mono">{formatClock(it.eta)}</span>
        </>
      );
      action = (
        <button className="ab" onClick={call((b) => b.pause(id))} title="Pause" aria-label={`Pause ${name}`}>
          <Icon name="pause" />
        </button>
      );
      break;
    case 'converting':
      middle = (
        <>
          <SegmentMeter fraction={1} />
          <span className="conv">Converting to KEPUB</span>
        </>
      );
      break;
    case 'paused':
      middle = (
        <>
          <SegmentMeter fraction={fraction} paused />
          <span className="pct mono">{pct}</span>
          <span className="spd word">Paused</span>
          <span />
        </>
      );
      action = (
        <button className="ab" onClick={call((b) => b.resume(id))} title="Resume" aria-label={`Resume ${name}`}>
          <Icon name="play" />
        </button>
      );
      break;
    case 'failed':
      middle = (
        <span className="wide fail">
          <Icon name="alert" />
          {it.error ?? 'Something went wrong'}
          {it.attempts > 0 && <span className="tries">{it.attempts === 1 ? '1 try' : `${it.attempts} tries`}</span>}
        </span>
      );
      action = (
        <button className="ab hot" onClick={call((b) => b.retry(id))} title="Retry" aria-label={`Retry ${name}`}>
          <Icon name="retry" />
        </button>
      );
      break;
    case 'done':
      middle = (
        <span className="wide done">
          <Icon name="check" />
          {it.error ?? (it.converted ? 'Done, converted to KEPUB' : 'Done')}
        </span>
      );
      action = (
        <button className="ab" onClick={call((b) => b.revealInFolder(id))} title="Show in folder" aria-label={`Show ${name} in folder`}>
          <Icon name="folder" />
        </button>
      );
      break;
    default:
      middle = (
        <>
          <SegmentMeter fraction={fraction} paused />
          <span />
          <span className="spd word" style={{ color: 'var(--dim)' }}>{nextUp ? 'Next up' : ''}</span>
          <span />
        </>
      );
  }

  const finished = it.state === 'done' || it.state === 'failed';

  return (
    <div className={`row ${it.state} ${dimmed ? 'dimmed' : ''}`} style={{ transform: `translateY(${top}px)` }} role="listitem">
      <div className={`badge ${badge.length > 4 ? 'long' : ''}`}>{badge}</div>
      <div className="name">
        <b title={name}>{name}</b>
        <span title={it.url}>{it.source_host}</span>
      </div>
      <span className="size mono">{size}</span>
      {middle}
      {action}
      {it.state !== 'converting' && (
        <button className="ab remove" onClick={call((b) => b.cancel(id))} title={finished ? 'Remove from list' : 'Cancel'}
          aria-label={`${finished ? 'Remove' : 'Cancel'} ${name}`}>
          <Icon name="x" />
        </button>
      )}
    </div>
  );
});
