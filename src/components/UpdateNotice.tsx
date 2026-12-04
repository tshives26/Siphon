import { useEffect, useRef, useState } from 'react';
import type { Update } from '@tauri-apps/plugin-updater';
import { isTauri } from '../lib/api';
import { useSettings } from '../store/settings';

type Stage = 'none' | 'downloading' | 'ready' | 'failed';

/** Checks GitHub once at launch. Downloads quietly and installs on restart. */
export function UpdateNotice() {
  const enabled = useSettings((s) => s.settings?.check_updates);
  const [stage, setStage] = useState<Stage>('none');
  const [version, setVersion] = useState('');
  const update = useRef<Update | null>(null);
  const checked = useRef(false);

  useEffect(() => {
    if (!isTauri || !enabled || checked.current) return;
    checked.current = true;
    void (async () => {
      try {
        const { check } = await import('@tauri-apps/plugin-updater');
        const found = await check();
        if (!found) return;
        update.current = found;
        setVersion(found.version);
        setStage('downloading');
        await found.download();
        setStage('ready');
      } catch {
        // Offline or no release yet. Stay quiet unless a download was under way.
        setStage((s) => (s === 'downloading' ? 'failed' : 'none'));
      }
    })();
  }, [enabled]);

  const restart = async () => {
    try {
      await update.current?.install();
      const { relaunch } = await import('@tauri-apps/plugin-process');
      await relaunch();
    } catch {
      setStage('failed');
    }
  };

  if (stage === 'none') return null;
  return (
    <div className="card update" role="status">
      {stage === 'downloading' && <span>New version available. Downloading {version}…</span>}
      {stage === 'failed' && <span>The update could not be downloaded. Siphon will try again next time.</span>}
      {stage === 'ready' && (
        <>
          <span>Version {version} is ready.</span>
          <button className="btn primary small" onClick={() => void restart()}>Restart to update</button>
        </>
      )}
      {stage !== 'ready' && <button className="btn quiet small" onClick={() => setStage('none')}>Hide</button>}
    </div>
  );
}
