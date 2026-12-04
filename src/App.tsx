import { useEffect, useState } from 'react';
import { api } from './lib/api';
import { hasLinks } from './lib/parseLinks';
import { connectQueue, useQueue } from './store/queue';
import { useSettings } from './store/settings';
import { About } from './components/About';
import { BatchCard } from './components/BatchCard';
import { EmptyState } from './components/EmptyState';
import { PasteBar } from './components/PasteBar';
import { QueueCard } from './components/QueueCard';
import { Rail } from './components/Rail';
import { Settings } from './components/Settings';
import { TitleBar } from './components/TitleBar';
import { UpdateNotice } from './components/UpdateNotice';

export default function App() {
  const [mac, setMac] = useState(/Mac/i.test(navigator.userAgent) && '__TAURI_INTERNALS__' in window);
  const [dialog, setDialog] = useState<'settings' | 'about' | null>(null);
  const [dropping, setDropping] = useState(false);
  const loaded = useQueue((s) => s.loaded);
  const empty = useQueue((s) => s.counts.all === 0);
  const toast = useQueue((s) => s.toast);

  useEffect(() => {
    let off: (() => void)[] = [];
    let gone = false;
    void (async () => {
      const b = await api();
      const info = await b.info();
      setMac(info.mac);
      document.documentElement.dataset.platform = info.mac ? 'mac' : 'win';
      await useSettings.getState().load();
      const a = await connectQueue();
      const d = await b.onDrop((r) => useQueue.getState().report(r), setDropping);
      off = [a, d];
      if (gone) off.forEach((f) => f());
    })();
    return () => {
      gone = true;
      off.forEach((f) => f());
    };
  }, []);

  // Pasting anywhere adds links, unless the text has none and a field wants it.
  useEffect(() => {
    const paste = (e: ClipboardEvent) => {
      const text = e.clipboardData?.getData('text') ?? '';
      const target = e.target as HTMLElement | null;
      const inField = target?.tagName === 'INPUT';
      if (inField && target?.id !== 'paste-field') return;
      if (!hasLinks(text)) {
        if (!inField && text.trim()) useQueue.getState().say('No links found');
        return;
      }
      e.preventDefault();
      void useQueue.getState().addText(text);
    };
    const noMenu = (e: MouseEvent) => {
      if ((e.target as HTMLElement).tagName !== 'INPUT') e.preventDefault();
    };
    window.addEventListener('paste', paste);
    window.addEventListener('contextmenu', noMenu);
    return () => {
      window.removeEventListener('paste', paste);
      window.removeEventListener('contextmenu', noMenu);
    };
  }, []);

  return (
    <div className="app">
      <Rail onSettings={() => setDialog('settings')} />
      <main className="main">
        <TitleBar mac={mac} />
        <PasteBar />
        {!loaded ? null : empty ? (
          <EmptyState />
        ) : (
          <>
            <BatchCard />
            <QueueCard />
          </>
        )}
      </main>
      {dialog === 'settings' && <Settings onClose={() => setDialog(null)} onAbout={() => setDialog('about')} />}
      {dialog === 'about' && <About onClose={() => setDialog(null)} />}
      <UpdateNotice />
      {toast && <div className="toast" role="status">{toast}</div>}
      {dropping && <div className="dropveil">Drop to import the list</div>}
    </div>
  );
}
