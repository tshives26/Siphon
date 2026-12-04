/** 40 ticks. The filled part is always a whole number of ticks. */
export function SegmentMeter({ fraction, paused = false }: { fraction: number; paused?: boolean }) {
  const f = Math.max(0, Math.min(1, fraction || 0));
  let ticks = Math.round(f * 40);
  if (f > 0 && ticks === 0) ticks = 1;
  if (f < 1 && ticks === 40) ticks = 39;
  return (
    <div className="seg" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(f * 100)}>
      {ticks > 0 && <i style={{ width: ticks * 6, ...(paused ? ({ '--c': 'var(--dim)' } as React.CSSProperties) : {}) }} />}
    </div>
  );
}
