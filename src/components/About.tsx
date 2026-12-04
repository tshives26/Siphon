import { useEffect, useState } from 'react';
import icon from '../assets/icon.png';
import credits from '../assets/credits.json';
import { api } from '../lib/api';
import { REPO_URL } from '../lib/links';
import { Dialog } from './Dialog';

interface Credit {
  name: string;
  version?: string;
  license: string;
}

const HAND: Credit[] = [
  { name: 'kepubify', license: 'MIT' },
  { name: 'Geist and Geist Mono', license: 'OFL-1.1' },
];

export function About({ onClose }: { onClose(): void }) {
  const [version, setVersion] = useState('');
  useEffect(() => {
    void api().then((b) => b.info()).then((i) => setVersion(i.version));
  }, []);
  const open = (url: string) => () => void api().then((b) => b.openUrl(url));
  const list = [...HAND, ...(credits as Credit[])];

  return (
    <Dialog title="About" onClose={onClose}>
      <div className="about">
        <img src={icon} alt="" />
        <h3>Siphon</h3>
        <p className="mono">Version {version}</p>
        <p>Free and open source under the MIT licence. Siphon collects nothing.</p>
        <div className="links">
          <button className="btn" onClick={open(REPO_URL)}>GitHub page</button>
          <button className="btn" onClick={open(`${REPO_URL}/blob/main/LICENSE`)}>Licence</button>
        </div>
        <div className="credits">
          <h4>Siphon is built with</h4>
          <ul>
            {list.map((c) => (
              <li key={`${c.name}@${c.version ?? ''}`}>
                <span title={c.version ? `${c.name} ${c.version}` : c.name}>{c.name}</span>
                <span>{c.license}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </Dialog>
  );
}
