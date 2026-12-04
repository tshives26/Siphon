import { describe, expect, it } from 'vitest';
import { badgeFor, displayName, formatBytes, formatClock, formatEtaWords, formatSpeed } from './format';

describe('format', () => {
  it('sizes', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(48.2 * 1024 * 1024)).toBe('48.2 MB');
    expect(formatBytes(2.4 * 1024 ** 3)).toBe('2.4 GB');
    expect(formatBytes(null)).toBe('');
  });
  it('speeds and times', () => {
    expect(formatSpeed(2.1 * 1024 * 1024)).toBe('2.1 MB/s');
    expect(formatSpeed(0)).toBe('');
    expect(formatClock(4)).toBe('0:04');
    expect(formatClock(392)).toBe('6:32');
    expect(formatClock(3729)).toBe('1:02:09');
    expect(formatEtaWords(960)).toBe('About 16 min left');
    expect(formatEtaWords(20)).toBe('Less than a minute left');
    expect(formatEtaWords(7500)).toBe('About 2 hr 5 min left');
  });
  it('names and badges', () => {
    expect(displayName(null, 'https://a.example/files/My%20Book.epub?x=1')).toBe('My Book.epub');
    expect(displayName('real.pdf', 'https://a.example/x')).toBe('real.pdf');
    expect(badgeFor('report.pdf')).toBe('PDF');
    expect(badgeFor('book.kepub.epub')).toBe('KEPUB');
    expect(badgeFor('noext')).toBe('FILE');
  });
});
