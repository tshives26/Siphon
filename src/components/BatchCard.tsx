import { useEffect, useState } from 'react';
import { api } from '../lib/api';
import { formatEtaWords, formatSpeed } from '../lib/format';
import { useQueue } from '../store/queue';
import { FileMap } from './FileMap';

const R = 61.5;
const C = 2 * Math.PI * R;

export function BatchCard() {
  const c = useQueue((s) => s.counts);
  const summary = useQueue((s) => s.summary);
  const [sure, setSure] = useState(false);

  useEffect(() => {
    if (!sure) return;
    const t = setTimeout(() => setSure(false), 3000);
    return () => clearTimeout(t);
  }, [sure]);

  const fraction = c.all ? c.done / c.all : 0;
  const pct = Math.floor(fraction * 100);
  const running = c.active + c.waiting > 0;
  const unfinished = running || c.paused > 0;

  let label = 'Current batch';
  let sub: string;
  if (running) {
    const eta = formatEtaWords(summary.eta);
    const speed = formatSpeed(summary.speed);
    sub = eta && speed ? `${eta} at ${speed}` : speed ? `Downloading at ${speed}` : 'Working…';
  } else if (c.paused > 0) {
    sub = 'Paused';
  } else {
    label = 'Batch finished';
    sub = c.attention
      ? `${c.attention.toLocaleString('en-US')} ${c.attention === 1 ? 'file needs' : 'files need'} attention`
      : 'Everything downloaded';
  }

  const call = (fn: (b: Awaited<ReturnType<typeof api>>) => Promise<void>) => () => void api().then(fn);

  return (
    <section className="card batch" aria-label="Current batch">
      <div className="ring">
        <svg width="132" height="132" viewBox="0 0 132 132">
          <circle className="track" cx="66" cy="66" r={R} />
          {fraction > 0 && (
            <circle className="arc" cx="66" cy="66" r={R} strokeDasharray={C} strokeDashoffset={C * (1 - fraction)} />
          )}
        </svg>
        <b><span>{pct}<small>%</small></span></b>
      </div>

      <div className="headline">
        <div className="label">{label}</div>
        <div className="count">
          <b>{c.done.toLocaleString('en-US')}</b>
          <span>of {c.all.toLocaleString('en-US')} {c.all === 1 ? 'file' : 'files'}</span>
        </div>
        <div className="sub">{sub}</div>
        <div className="acts">
          {running ? (
            <button className="btn" onClick={call((b) => b.pauseAll())}>Pause all</button>
          ) : c.paused > 0 ? (
            <button className="btn" onClick={call((b) => b.resumeAll())}>Resume all</button>
          ) : c.attention > 0 ? (
            <button className="btn" onClick={call((b) => b.retryFailed())}>Retry failed</button>
          ) : (
            <button className="btn" onClick={call((b) => b.clearCompleted())}>Clear list</button>
          )}
          {unfinished && (
            <button
              className="btn quiet"
              onClick={() => {
                if (!sure) return setSure(true);
                setSure(false);
                void api().then((b) => b.cancelAll());
              }}
            >
              {sure ? 'Cancel everything?' : 'Cancel all'}
            </button>
          )}
        </div>
      </div>

      <FileMap />
    </section>
  );
}
