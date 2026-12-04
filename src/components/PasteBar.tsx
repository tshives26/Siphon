import { useState } from 'react';
import { hasLinks } from '../lib/parseLinks';
import { useQueue } from '../store/queue';
import { Icon } from './Icon';

export function PasteBar() {
  const [text, setText] = useState('');
  const addText = useQueue((s) => s.addText);
  const importList = useQueue((s) => s.importList);
  const say = useQueue((s) => s.say);

  const submit = () => {
    if (!text.trim()) return;
    if (!hasLinks(text)) {
      say('No links found');
      return;
    }
    void addText(text);
    setText('');
  };

  return (
    <div className="card paste">
      <Icon name="link" />
      <input
        id="paste-field"
        value={text}
        placeholder="Paste links, or drop a list anywhere"
        aria-label="Links to download"
        spellCheck={false}
        autoComplete="off"
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => e.key === 'Enter' && submit()}
      />
      <button className="btn" onClick={() => void importList()}>
        <Icon name="import" /> Import list
      </button>
      <button className="btn primary" onClick={submit}>Add links</button>
    </div>
  );
}
