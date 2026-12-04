// One doorway to the core. Inside the app it calls the Rust commands.
// In a plain browser (pnpm dev) it uses a fake engine so the interface
// can be worked on without building the app.

import type { AddResult, Item, Settings } from './types';

export type Unlisten = () => void;

export interface AppInfo {
  version: string;
  mac: boolean;
  tauri: boolean;
}

export interface Backend {
  info(): Promise<AppInfo>;
  getQueue(): Promise<Item[]>;
  addLinks(text: string): Promise<AddResult>;
  /** Opens a file picker and imports the chosen list. Null if cancelled. */
  importList(): Promise<AddResult | null>;
  pause(id: number): Promise<void>;
  resume(id: number): Promise<void>;
  cancel(id: number): Promise<void>;
  retry(id: number): Promise<void>;
  pauseAll(): Promise<void>;
  resumeAll(): Promise<void>;
  retryFailed(): Promise<void>;
  cancelAll(): Promise<void>;
  clearCompleted(): Promise<void>;
  getSettings(): Promise<Settings>;
  setSettings(s: Settings): Promise<Settings>;
  pickFolder(): Promise<string | null>;
  revealInFolder(id: number): Promise<void>;
  openDownloadFolder(): Promise<void>;
  openUrl(url: string): Promise<void>;
  listen<T>(event: string, cb: (payload: T) => void): Promise<Unlisten>;
  /** Files dropped on the window. */
  onDrop(onResult: (r: AddResult) => void, onHover: (over: boolean) => void): Promise<Unlisten>;
  windowAction(action: 'minimize' | 'maximize' | 'close'): Promise<void>;
}

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

let backend: Promise<Backend> | null = null;

export function api(): Promise<Backend> {
  if (!backend) {
    backend = isTauri
      ? import('./tauriBackend').then((m) => m.tauriBackend)
      : import('./mock').then((m) => m.mockBackend);
  }
  return backend;
}
