import { describe, expect, it } from 'vitest';
import { describeAdd, hasLinks, parseLinks } from './parseLinks';

describe('parseLinks', () => {
  it('finds links in messy text', () => {
    const r = parseLinks('see https://a.example/x.pdf, and (http://b.example/y.zip). Also HTTPS://C.example/z');
    expect(r.links).toEqual(['https://a.example/x.pdf', 'http://b.example/y.zip', 'https://c.example/z']);
  });
  it('ignores other schemes', () => {
    expect(parseLinks('ftp://a.example/x file:///c:/x javascript:alert(1)').links).toEqual([]);
  });
  it('removes duplicates', () => {
    const r = parseLinks('https://a.example/x\nhttps://a.example/x');
    expect(r.links.length).toBe(1);
    expect(r.duplicates).toBe(1);
  });
  it('scans every csv cell', () => {
    const r = parseLinks('n,l\nA,https://a.example/1.pdf,https://a.example/2.pdf\n"B","https://a.example/3.pdf"', true);
    expect(r.links.length).toBe(3);
  });
  it('keeps balanced brackets', () => {
    expect(parseLinks('(https://a.example/wiki/X_(Y))').links).toEqual(['https://a.example/wiki/X_(Y)']);
  });
  it('spots links', () => {
    expect(hasLinks('hello https://a.example')).toBe(true);
    expect(hasLinks('hello')).toBe(false);
  });
  it('describes the result', () => {
    expect(describeAdd({ added: 118, duplicates: 2, invalid: 0 })).toBe('118 added, 2 duplicates skipped');
    expect(describeAdd({ added: 0, duplicates: 0, invalid: 0 })).toBe('No links found');
  });
});
