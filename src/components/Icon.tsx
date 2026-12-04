// Simple line icons: 18 px, 1.6 px stroke, rounded ends.
const PATHS: Record<string, string> = {
  link: 'M7.6 10.4a3.4 3.4 0 0 0 4.8 0l2.4-2.4a3.4 3.4 0 0 0-4.8-4.8l-.9.9M10.4 7.6a3.4 3.4 0 0 0-4.8 0l-2.4 2.4a3.4 3.4 0 0 0 4.8 4.8l.9-.9',
  list: 'M6.5 4.5h8.5M6.5 9h8.5M6.5 13.5h8.5M3 4.5h.01M3 9h.01M3 13.5h.01',
  done: 'M9 16.2A7.2 7.2 0 1 0 9 1.8a7.2 7.2 0 0 0 0 14.4ZM5.9 9.2l2.1 2.1 4.1-4.4',
  alert: 'M9 16.2A7.2 7.2 0 1 0 9 1.8a7.2 7.2 0 0 0 0 14.4ZM9 5.6v4M9 12.4h.01',
  folder: 'M2.2 5.2c0-.9.7-1.6 1.6-1.6h3l1.7 1.9h5.7c.9 0 1.6.7 1.6 1.6v5.7c0 .9-.7 1.6-1.6 1.6H3.8c-.9 0-1.6-.7-1.6-1.6V5.2Z',
  sun: 'M9 12.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4ZM9 1.6v1.5M9 14.9v1.5M1.6 9h1.5M14.9 9h1.5M3.8 3.8l1 1M13.2 13.2l1 1M3.8 14.2l1-1M13.2 4.8l1-1',
  moon: 'M15.4 10.4A6.6 6.6 0 0 1 7.6 2.6a6.6 6.6 0 1 0 7.8 7.8Z',
  settings: 'M2.5 5.2h6.3M12.4 5.2h3.1M2.5 12.8h3.1M9.2 12.8h6.3M10.6 7a1.8 1.8 0 1 0 0-3.6 1.8 1.8 0 0 0 0 3.6ZM7.4 14.6a1.8 1.8 0 1 0 0-3.6 1.8 1.8 0 0 0 0 3.6Z',
  pause: 'M6.4 4v10M11.6 4v10',
  play: 'M6 3.8v10.4l8.2-5.2L6 3.8Z',
  retry: 'M15 9a6 6 0 1 1-1.9-4.4M15 2.8v3.4h-3.4',
  x: 'M4.5 4.5l9 9M13.5 4.5l-9 9',
  check: 'M3.8 9.6l3.4 3.4 7-7.6',
  import: 'M9 2.6v8.2M5.6 7.6 9 11l3.4-3.4M3 12.6v1.2c0 .9.7 1.6 1.6 1.6h8.8c.9 0 1.6-.7 1.6-1.6v-1.2',
  info: 'M9 16.2A7.2 7.2 0 1 0 9 1.8a7.2 7.2 0 0 0 0 14.4ZM9 8.2v4.2M9 5.6h.01',
  minus: 'M4.5 9h9',
  plus: 'M4.5 9h9M9 4.5v9',
};

export function Icon({ name, size = 18 }: { name: keyof typeof PATHS | string; size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth={1.6}
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={PATHS[name]} />
    </svg>
  );
}
