//! Continuing a partial download with HTTP ranges.

use std::path::{Path, PathBuf};

/// `name.ext.part`, next to the finished file.
pub fn part_path(dest: &Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

/// The value for `If-Range`: a strong ETag, or else Last-Modified.
/// Weak ETags cannot be used to continue a download.
pub fn validator(etag: Option<&str>, last_modified: Option<&str>) -> Option<String> {
    match etag {
        Some(e) if !e.trim().is_empty() && !e.trim_start().starts_with("W/") => Some(e.to_string()),
        _ => last_modified.filter(|l| !l.trim().is_empty()).map(str::to_string),
    }
}

/// Headers for continuing from `offset`, or None when the file must start again.
pub fn range_headers(offset: u64, etag: Option<&str>, last_modified: Option<&str>) -> Option<[(&'static str, String); 2]> {
    if offset == 0 {
        return None;
    }
    let v = validator(etag, last_modified)?;
    Some([("Range", format!("bytes={offset}-")), ("If-Range", v)])
}

/// Total size from `Content-Range: bytes 100-999/1000`.
pub fn total_from_content_range(value: &str) -> Option<u64> {
    value.rsplit('/').next()?.trim().parse().ok()
}

/// First byte from `Content-Range: bytes 100-999/1000`.
pub fn start_from_content_range(value: &str) -> Option<u64> {
    let range = value.trim().strip_prefix("bytes")?.trim();
    range.split('-').next()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_file_name() {
        assert_eq!(part_path(Path::new("a/book.epub")), PathBuf::from("a/book.epub.part"));
    }

    #[test]
    fn needs_a_validator_and_bytes() {
        assert!(range_headers(0, Some("\"abc\""), None).is_none());
        assert!(range_headers(10, None, None).is_none());
        assert!(range_headers(10, Some("W/\"abc\""), None).is_none());
        let h = range_headers(10, Some("\"abc\""), Some("Tue, 01 Dec 2026 10:00:00 GMT")).unwrap();
        assert_eq!(h[0].1, "bytes=10-");
        assert_eq!(h[1].1, "\"abc\"");
        let h = range_headers(10, Some("W/\"abc\""), Some("Tue, 01 Dec 2026 10:00:00 GMT")).unwrap();
        assert_eq!(h[1].1, "Tue, 01 Dec 2026 10:00:00 GMT");
    }

    #[test]
    fn reads_content_range() {
        assert_eq!(total_from_content_range("bytes 100-999/1000"), Some(1000));
        assert_eq!(total_from_content_range("bytes 100-999/*"), None);
        assert_eq!(start_from_content_range("bytes 100-999/1000"), Some(100));
    }
}
