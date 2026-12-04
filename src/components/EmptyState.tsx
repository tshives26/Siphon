import icon from '../assets/icon.png';
import { useQueue } from '../store/queue';
import { Icon } from './Icon';

export function EmptyState() {
  const importList = useQueue((s) => s.importList);
  return (
    <div className="empty" data-tauri-drag-region>
      <img src={icon} alt="" />
      <h1>Paste links to start</h1>
      <p>Every file in the list is downloaded for you. EPUB books are converted for Kobo.</p>
      <button className="btn" onClick={() => void importList()}>
        <Icon name="import" /> Import list
      </button>
    </div>
  );
}
