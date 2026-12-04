import icon from '../assets/icon.png';
import { api } from '../lib/api';
import { useQueue } from '../store/queue';
import { useSettings } from '../store/settings';
import { Icon } from './Icon';

export function Rail({ onSettings }: { onSettings(): void }) {
  const filter = useQueue((s) => s.filter);
  const setFilter = useQueue((s) => s.setFilter);
  const attention = useQueue((s) => s.counts.attention);
  const shown = useSettings((s) => s.shown);
  const toggleTheme = useSettings((s) => s.toggleTheme);

  return (
    <nav className="rail" data-tauri-drag-region aria-label="Main">
      <img className="logo" src={icon} alt="Siphon" />
      <button className={`rb ${filter === 'all' ? 'on' : ''}`} onClick={() => setFilter('all')} title="All files" aria-label="All files">
        <Icon name="list" />
      </button>
      <button className={`rb ${filter === 'done' ? 'on' : ''}`} onClick={() => setFilter('done')} title="Completed" aria-label="Completed">
        <Icon name="done" />
      </button>
      <button className={`rb ${filter === 'attention' ? 'on' : ''}`} onClick={() => setFilter('attention')} title="Needs attention"
        aria-label={attention ? `Needs attention, ${attention}` : 'Needs attention'}>
        <Icon name="alert" />
        {attention > 0 && <span className="dot" />}
      </button>
      <button className="rb" onClick={() => void api().then((b) => b.openDownloadFolder())} title="Open download folder" aria-label="Open download folder">
        <Icon name="folder" />
      </button>
      <div className="spacer" data-tauri-drag-region />
      <button className="rb" onClick={toggleTheme} title={shown === 'dark' ? 'Switch to light' : 'Switch to dark'} aria-label="Switch theme">
        <Icon name={shown === 'dark' ? 'sun' : 'moon'} />
      </button>
      <button className="rb" onClick={onSettings} title="Settings" aria-label="Settings">
        <Icon name="settings" />
      </button>
    </nav>
  );
}
