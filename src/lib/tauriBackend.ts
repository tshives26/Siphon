import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { getVersion } from '@tauri-apps/api/app';
import { open } from '@tauri-apps/plugin-dialog';
import type { Backend } from './api';
import type { AddResult, Item, Settings } from './types';

const isList = (p: string) => /\.(txt|csv)$/i.test(p);

export const tauriBackend: Backend = {
  async info() {
    return {
      version: await getVersion(),
      mac: /Mac/i.test(navigator.userAgent),
      tauri: true,
    };
  },
  getQueue: () => invoke<Item[]>('get_queue'),
  addLinks: (text) => invoke<AddResult>('add_links', { text }),
  async importList() {
    const path = await open({
      multiple: false,
      directory: false,
      title: 'Import a list of links',
      filters: [{ name: 'Lists', extensions: ['txt', 'csv'] }],
    });
    if (!path || Array.isArray(path)) return null;
    return invoke<AddResult>('import_file', { path });
  },
  pause: (id) => invoke('pause', { id }),
  resume: (id) => invoke('resume', { id }),
  cancel: (id) => invoke('cancel', { id }),
  retry: (id) => invoke('retry', { id }),
  pauseAll: () => invoke('pause_all'),
  resumeAll: () => invoke('resume_all'),
  retryFailed: () => invoke('retry_failed'),
  cancelAll: () => invoke('cancel_all'),
  clearCompleted: () => invoke('clear_completed'),
  getSettings: () => invoke<Settings>('get_settings'),
  setSettings: (settings) => invoke<Settings>('set_settings', { settings }),
  pickFolder: () => invoke<string | null>('pick_folder'),
  revealInFolder: (id) => invoke('reveal_in_folder', { id }),
  openDownloadFolder: () => invoke('open_download_folder'),
  openUrl: (url) => invoke('open_url', { url }),
  async listen<T>(event: string, cb: (payload: T) => void) {
    return listen<T>(event, (e) => cb(e.payload));
  },
  async onDrop(onResult, onHover) {
    return getCurrentWebview().onDragDropEvent(async (e) => {
      const p = e.payload;
      if (p.type === 'enter' || p.type === 'over') onHover(true);
      else if (p.type === 'leave') onHover(false);
      else if (p.type === 'drop') {
        onHover(false);
        const total: AddResult = { added: 0, duplicates: 0, invalid: 0 };
        for (const path of p.paths.filter(isList)) {
          try {
            const r = await invoke<AddResult>('import_file', { path });
            total.added += r.added;
            total.duplicates += r.duplicates;
            total.invalid += r.invalid;
          } catch {
            /* unreadable file: counted as nothing */
          }
        }
        onResult(total);
      }
    });
  },
  async windowAction(action) {
    const w = getCurrentWindow();
    if (action === 'minimize') await w.minimize();
    else if (action === 'maximize') await w.toggleMaximize();
    else await w.close();
  },
};
