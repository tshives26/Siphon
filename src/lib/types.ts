export type ItemState =
  | 'queued'
  | 'downloading'
  | 'paused'
  | 'converting'
  | 'done'
  | 'failed'
  | 'cancelled';

export interface Item {
  id: number;
  url: string;
  source_host: string;
  file_name: string | null;
  dest_path: string | null;
  state: ItemState;
  bytes_total: number | null;
  bytes_done: number;
  attempts: number;
  error: string | null;
  converted: boolean;
  position: number;
  /** Bytes per second, averaged over the last 5 seconds. Live only. */
  speed: number;
  /** Seconds left. Live only. */
  eta: number | null;
  /** Short live note such as "Retrying in 8 s". */
  note: string | null;
}

export interface Progress {
  id: number;
  bytes_done: number;
  bytes_total: number | null;
  speed: number;
  eta: number | null;
}

export interface BatchSummary {
  speed: number;
  eta: number | null;
}

export interface AddResult {
  added: number;
  duplicates: number;
  invalid: number;
}

export type Theme = 'light' | 'dark' | 'auto';
export type OnConflict = 'rename' | 'skip' | 'overwrite';

export interface Settings {
  download_dir: string;
  max_concurrent: number;
  speed_limit_kbps: number;
  retries: number;
  on_conflict: OnConflict;
  convert_epub: boolean;
  theme: Theme;
  notify_on_complete: boolean;
  resume_on_launch: boolean;
  check_updates: boolean;
}

export type Filter = 'all' | 'active' | 'queued' | 'done' | 'attention';
