import { useEffect, useState } from 'react';
import { api } from '../lib/api';
import { useSettings } from '../store/settings';
import type { OnConflict, Settings as S, Theme } from '../lib/types';
import { Dialog } from './Dialog';
import { Icon } from './Icon';

function Row({ title, hint, path, children }: { title: string; hint?: string; path?: boolean; children: React.ReactNode }) {
  return (
    <div className="set">
      <div>
        <div className="t">{title}</div>
        {hint && <div className={`d ${path ? 'path' : ''}`}>{hint}</div>}
      </div>
      {children}
    </div>
  );
}

function Switch({ on, onChange, label }: { on: boolean; onChange(v: boolean): void; label: string }) {
  return <button className="switch" role="switch" aria-checked={on} aria-label={label} onClick={() => onChange(!on)} />;
}

function Stepper({ value, min, max, onChange, label }: { value: number; min: number; max: number; onChange(v: number): void; label: string }) {
  return (
    <div className="step" role="group" aria-label={label}>
      <button disabled={value <= min} onClick={() => onChange(value - 1)} aria-label={`Fewer: ${label}`}><Icon name="minus" size={16} /></button>
      <output className="mono">{value}</output>
      <button disabled={value >= max} onClick={() => onChange(value + 1)} aria-label={`More: ${label}`}><Icon name="plus" size={16} /></button>
    </div>
  );
}

function Choice<T extends string>({ value, options, onChange, label }: { value: T; options: [T, string][]; onChange(v: T): void; label: string }) {
  return (
    <div className="segc" role="radiogroup" aria-label={label}>
      {options.map(([v, text]) => (
        <button key={v} role="radio" aria-checked={value === v} onClick={() => onChange(v)}>{text}</button>
      ))}
    </div>
  );
}

export function Settings({ onClose, onAbout }: { onClose(): void; onAbout(): void }) {
  const s = useSettings((st) => st.settings);
  const update = useSettings((st) => st.update);
  const [limit, setLimit] = useState('');

  useEffect(() => {
    if (s) setLimit(String(s.speed_limit_kbps));
  }, [s?.speed_limit_kbps]);

  if (!s) return null;
  const set = (patch: Partial<S>) => void update(patch);

  const commitLimit = () => {
    const n = Math.max(0, Math.min(10_000_000, parseInt(limit, 10) || 0));
    setLimit(String(n));
    if (n !== s.speed_limit_kbps) set({ speed_limit_kbps: n });
  };

  const pick = async () => {
    const dir = await (await api()).pickFolder();
    if (dir) set({ download_dir: dir });
  };

  return (
    <Dialog title="Settings" onClose={onClose}>
      <Row title="Save folder" hint={s.download_dir} path>
        <button className="btn" onClick={() => void pick()}>Change</button>
      </Row>
      <Row title="Simultaneous downloads" hint="How many files download at once">
        <Stepper value={s.max_concurrent} min={1} max={8} onChange={(v) => set({ max_concurrent: v })} label="Simultaneous downloads" />
      </Row>
      <Row title="Speed limit" hint="Shared by all downloads. 0 means no limit">
        <label className="field">
          <input className="mono" inputMode="numeric" value={limit} aria-label="Speed limit in kilobytes per second"
            onChange={(e) => setLimit(e.target.value.replace(/\D/g, '').slice(0, 8))}
            onBlur={commitLimit} onKeyDown={(e) => e.key === 'Enter' && commitLimit()} />
          <span>KB/s</span>
        </label>
      </Row>
      <Row title="Retries" hint="Tries again after 2, 8 and 30 seconds">
        <Stepper value={s.retries} min={0} max={10} onChange={(v) => set({ retries: v })} label="Retries" />
      </Row>
      <Row title="If a file already exists">
        <Choice<OnConflict> value={s.on_conflict} label="If a file already exists" onChange={(v) => set({ on_conflict: v })}
          options={[['rename', 'Rename'], ['skip', 'Skip'], ['overwrite', 'Overwrite']]} />
      </Row>
      <Row title="Convert EPUB to KEPUB" hint="For Kobo e-readers. The original EPUB is removed after a successful conversion">
        <Switch on={s.convert_epub} onChange={(v) => set({ convert_epub: v })} label="Convert EPUB to KEPUB" />
      </Row>
      <Row title="Theme">
        <Choice<Theme> value={s.theme} label="Theme" onChange={(v) => set({ theme: v })}
          options={[['light', 'Light'], ['dark', 'Dark'], ['auto', 'Auto']]} />
      </Row>
      <Row title="Notify when a batch finishes">
        <Switch on={s.notify_on_complete} onChange={(v) => set({ notify_on_complete: v })} label="Notify when a batch finishes" />
      </Row>
      <Row title="Resume downloads on launch" hint="Otherwise the queue waits until you press Resume all">
        <Switch on={s.resume_on_launch} onChange={(v) => set({ resume_on_launch: v })} label="Resume downloads on launch" />
      </Row>
      <Row title="Check for updates" hint="Looks at GitHub when Siphon starts. Nothing else is ever sent">
        <Switch on={s.check_updates} onChange={(v) => set({ check_updates: v })} label="Check for updates" />
      </Row>
      <Row title="About Siphon" hint="Version, licence and credits">
        <button className="btn" onClick={onAbout}><Icon name="info" /> About</button>
      </Row>
    </Dialog>
  );
}
