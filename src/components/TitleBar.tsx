import { api } from '../lib/api';

const act = (a: 'minimize' | 'maximize' | 'close') => () => void api().then((b) => b.windowAction(a));

/** Drag strip across the top. On Windows it also holds the window buttons. */
export function TitleBar({ mac }: { mac: boolean }) {
  return (
    <div className="titlebar" data-tauri-drag-region>
      {!mac && (
        <div className="winbtns">
          <button className="winbtn" onClick={act('minimize')} aria-label="Minimise" tabIndex={-1}>
            <svg width="10" height="10" viewBox="0 0 10 10" stroke="currentColor" strokeWidth="1"><path d="M0 5.5h10" /></svg>
          </button>
          <button className="winbtn" onClick={act('maximize')} aria-label="Maximise" tabIndex={-1}>
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1"><rect x=".5" y=".5" width="9" height="9" rx="1.5" /></svg>
          </button>
          <button className="winbtn close" onClick={act('close')} aria-label="Close" tabIndex={-1}>
            <svg width="10" height="10" viewBox="0 0 10 10" stroke="currentColor" strokeWidth="1"><path d="M0 0l10 10M10 0L0 10" /></svg>
          </button>
        </div>
      )}
    </div>
  );
}
