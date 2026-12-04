import { memo } from 'react';
import { useQueue } from '../store/queue';

const CLASS: Record<string, string> = { d: 'cell done', a: 'cell active', q: 'cell', f: 'cell failed' };

const Cells = memo(function Cells({ sig }: { sig: string }) {
  return (
    <div className={`cells ${sig.length > 180 ? 'small' : ''}`}>
      {Array.from(sig, (ch, i) => (
        <div key={i} className={CLASS[ch]} />
      ))}
    </div>
  );
});

export function FileMap() {
  const sig = useQueue((s) => s.mapSig);
  const c = useQueue((s) => s.counts);
  return (
    <div className="map">
      <div className="label">Every file in this batch</div>
      <Cells sig={sig} />
      <div className="legend">
        <span><i className="cell done" />{c.done.toLocaleString('en-US')} done</span>
        <span><i className="cell active" />{c.active.toLocaleString('en-US')} downloading</span>
        <span><i className="cell" />{c.queued.toLocaleString('en-US')} queued</span>
        {c.attention > 0 && (
          <span><i className="cell failed" />{c.attention.toLocaleString('en-US')} {c.attention === 1 ? 'needs' : 'need'} attention</span>
        )}
      </div>
    </div>
  );
}
