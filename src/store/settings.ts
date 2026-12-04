import { create } from 'zustand';
import { api } from '../lib/api';
import type { Settings, Theme } from '../lib/types';

interface SettingsState {
  settings: Settings | null;
  /** The theme actually on screen. */
  shown: 'light' | 'dark';
  load(): Promise<void>;
  update(patch: Partial<Settings>): Promise<void>;
  toggleTheme(): void;
}

const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)');

function apply(theme: Theme): 'light' | 'dark' {
  const shown = theme === 'auto' ? (systemDark().matches ? 'dark' : 'light') : theme;
  document.documentElement.dataset.theme = shown;
  return shown;
}

export const useSettings = create<SettingsState>((set, get) => ({
  settings: null,
  shown: apply('auto'),

  async load() {
    const settings = await (await api()).getSettings();
    set({ settings, shown: apply(settings.theme) });
  },

  async update(patch) {
    const current = get().settings;
    if (!current) return;
    const optimistic = { ...current, ...patch };
    set({ settings: optimistic, shown: apply(optimistic.theme) });
    try {
      const saved = await (await api()).setSettings(optimistic);
      set({ settings: saved, shown: apply(saved.theme) });
    } catch {
      set({ settings: current, shown: apply(current.theme) });
    }
  },

  toggleTheme() {
    void get().update({ theme: get().shown === 'dark' ? 'light' : 'dark' });
  },
}));

// Follow the system live while the theme is Auto.
systemDark().addEventListener('change', () => {
  const s = useSettings.getState();
  if (!s.settings || s.settings.theme === 'auto') useSettings.setState({ shown: apply('auto') });
});
