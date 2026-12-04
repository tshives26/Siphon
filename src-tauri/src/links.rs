//! Pulls every http and https address out of pasted or imported text.

use std::collections::HashSet;
use url::Url;

#[derive(Debug, Default)]
pub struct Extracted {
    /// (address, host) in the order found, without repeats.
    pub links: Vec<(String, String)>,
    pub duplicates: usize,
    pub invalid: usize,
}

fn starts_with_ci(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay[..needle.len()].eq_ignore_ascii_case(needle)
}

fn is_stop(ch: char) -> bool {
    ch.is_whitespace() || ch.is_control() || matches!(ch, '"' | '\'' | '<' | '>' | '`')
}

/// `csv` also ends an address at a comma or semicolon, so every cell is scanned.
pub fn extract(text: &str, csv: bool) -> Extracted {
    let bytes = text.as_bytes();
    let mut out = Extracted::default();
    let mut seen: HashSet<String> = HashSet::new();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        if !(starts_with_ci(rest, b"https://") || starts_with_ci(rest, b"http://")) {
            i += 1;
            continue;
        }
        let mut end = i;
        for (off, ch) in text[i..].char_indices() {
            if is_stop(ch) || (csv && (ch == ',' || ch == ';')) {
                break;
            }
            end = i + off + ch.len_utf8();
        }
        let full = &text[i..end];
        let mut raw = full.trim_end_matches(|c| matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}' | '\'' | '"'));
        // Keep a closing bracket that belongs to the address.
        if full[raw.len()..].starts_with(')') && raw.matches('(').count() > raw.matches(')').count() {
            raw = &full[..raw.len() + 1];
        }
        i = end.max(i + 1);

        match Url::parse(raw) {
            Ok(url) if matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|h| !h.is_empty()) => {
                let key = url.to_string();
                if seen.insert(key.clone()) {
                    let host = url.host_str().unwrap_or_default().to_string();
                    out.links.push((key, host));
                } else {
                    out.duplicates += 1;
                }
            }
            _ => out.invalid += 1,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn urls(text: &str, csv: bool) -> Vec<String> {
        extract(text, csv).links.into_iter().map(|l| l.0).collect()
    }

    #[test]
    fn finds_links_in_messy_text() {
        let got = urls("see https://a.example/x.pdf, and (http://b.example/y.zip). Also HTTPS://C.example/z", false);
        assert_eq!(got, ["https://a.example/x.pdf", "http://b.example/y.zip", "https://c.example/z"]);
    }

    #[test]
    fn ignores_other_schemes() {
        assert!(urls("ftp://a.example/x file:///c:/x javascript:alert(1) mailto:a@b.c", false).is_empty());
    }

    #[test]
    fn removes_duplicates() {
        let e = extract("https://a.example/x\nhttps://a.example/x\nhttps://a.example/y", false);
        assert_eq!(e.links.len(), 2);
        assert_eq!(e.duplicates, 1);
    }

    #[test]
    fn scans_every_csv_cell() {
        let got = urls("name,link\nA,https://a.example/1.pdf,https://a.example/2.pdf\n\"B\",\"https://a.example/3.pdf\"", true);
        assert_eq!(got.len(), 3);
        assert_eq!(got[2], "https://a.example/3.pdf");
    }

    #[test]
    fn keeps_commas_outside_csv() {
        assert_eq!(urls("https://a.example/a,b.pdf", false), ["https://a.example/a,b.pdf"]);
    }

    #[test]
    fn keeps_balanced_brackets() {
        assert_eq!(urls("(https://a.example/wiki/X_(Y))", false), ["https://a.example/wiki/X_(Y)"]);
    }

    #[test]
    fn counts_unusable_addresses() {
        let e = extract("http:// https://", false);
        assert!(e.links.is_empty());
        assert_eq!(e.invalid, 2);
    }

    #[test]
    fn records_the_host() {
        let e = extract("https://files.example.org:8443/a/b.zip", false);
        assert_eq!(e.links[0].1, "files.example.org");
    }
}
