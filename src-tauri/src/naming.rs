//! Working out a safe file name for a download.

use percent_encoding::percent_decode_str;
use url::Url;

const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
const MAX_LEN: usize = 200;

fn decode(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}

/// Reads `filename*=` (preferred) or `filename=` from a Content-Disposition header.
pub fn from_content_disposition(header: &str) -> Option<String> {
    let mut plain = None;
    for part in header.split(';') {
        let part = part.trim();
        let Some((key, value)) = part.split_once('=') else { continue };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if key == "filename*" {
            // filename*=UTF-8''na%C3%AFve.pdf
            let encoded = value.splitn(3, '\'').nth(2).unwrap_or(value);
            let name = decode(encoded.trim_matches('"'));
            if !name.trim().is_empty() {
                return Some(name);
            }
        } else if key == "filename" {
            let name = value.trim_matches('"').replace("\\\"", "\"");
            if !name.trim().is_empty() {
                plain = Some(name);
            }
        }
    }
    plain
}

/// The last part of the address, decoded.
pub fn from_url(url: &Url) -> Option<String> {
    let last = url.path_segments()?.filter(|s| !s.is_empty()).next_back()?;
    let name = decode(last);
    (!name.trim().is_empty()).then_some(name)
}

pub fn ext_for_content_type(content_type: &str) -> &'static str {
    let ct = content_type.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    match ct.as_str() {
        "application/pdf" => "pdf",
        "application/zip" | "application/x-zip-compressed" => "zip",
        "application/epub+zip" => "epub",
        "application/gzip" | "application/x-gzip" => "gz",
        "application/x-7z-compressed" => "7z",
        "application/x-rar-compressed" | "application/vnd.rar" => "rar",
        "application/x-tar" => "tar",
        "application/json" => "json",
        "application/xml" | "text/xml" => "xml",
        "application/msword" => "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
        "application/vnd.ms-excel" => "xls",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => "xlsx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => "pptx",
        "application/x-mobipocket-ebook" => "mobi",
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        "text/plain" => "txt",
        "text/html" => "html",
        "text/csv" => "csv",
        "audio/mpeg" => "mp3",
        "audio/mp4" => "m4a",
        "audio/flac" => "flac",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        _ => "bin",
    }
}

/// Makes a name safe on Windows and Mac. The result never contains a path separator.
pub fn sanitize(name: &str) -> String {
    let mut clean: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    clean = clean.trim().trim_end_matches(['.', ' ']).to_string();
    if clean.is_empty() {
        return "download".into();
    }
    let stem = clean.split('.').next().unwrap_or("").trim();
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(stem)) {
        clean.insert(0, '_');
    }
    if clean.chars().count() > MAX_LEN {
        let (stem, ext) = split_ext(&clean);
        let ext: String = ext.chars().take(20).collect();
        let keep = MAX_LEN.saturating_sub(ext.chars().count());
        let stem: String = stem.chars().take(keep).collect();
        clean = format!("{}{}", stem.trim_end_matches(['.', ' ']), ext);
    }
    clean
}

/// ("book", ".epub"). The extension keeps its dot and may be empty.
pub fn split_ext(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    }
}

/// Header first, then the address, then `download` plus a guessed extension.
pub fn pick_name(content_disposition: Option<&str>, url: &Url, content_type: Option<&str>) -> String {
    let raw = content_disposition.and_then(from_content_disposition).or_else(|| from_url(url));
    match raw {
        Some(name) => {
            // A header may carry a whole path. Keep only the last part.
            let last = name.rsplit(['/', '\\']).next().unwrap_or(&name).to_string();
            let clean = sanitize(&last);
            if clean == "download" {
                format!("download.{}", ext_for_content_type(content_type.unwrap_or("")))
            } else {
                clean
            }
        }
        None => format!("download.{}", ext_for_content_type(content_type.unwrap_or(""))),
    }
}

/// `file.pdf`, then `file (2).pdf`, `file (3).pdf` until one is free.
pub fn unique_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = split_ext(name);
    let mut n = 2u32;
    loop {
        let candidate = format!("{stem} ({n}){ext}");
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn header_name_wins() {
        let n = pick_name(Some("attachment; filename=\"report 2026.pdf\""), &url("https://a.example/get?id=4"), None);
        assert_eq!(n, "report 2026.pdf");
    }

    #[test]
    fn extended_header_is_decoded() {
        let n = from_content_disposition("attachment; filename=\"x.pdf\"; filename*=UTF-8''na%C3%AFve%20file.pdf");
        assert_eq!(n.as_deref(), Some("naïve file.pdf"));
    }

    #[test]
    fn falls_back_to_the_address() {
        assert_eq!(pick_name(None, &url("https://a.example/files/My%20Book.epub?x=1"), None), "My Book.epub");
    }

    #[test]
    fn falls_back_to_content_type() {
        assert_eq!(pick_name(None, &url("https://a.example/"), Some("application/pdf; charset=binary")), "download.pdf");
        assert_eq!(pick_name(None, &url("https://a.example/"), None), "download.bin");
    }

    #[test]
    fn strips_forbidden_characters() {
        assert_eq!(sanitize("a<b>c:d\"e|f?g*h\u{7}.txt"), "abcdefgh.txt");
        assert_eq!(sanitize("  name.  . "), "name");
    }

    #[test]
    fn avoids_reserved_names() {
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("com1.txt"), "_com1.txt");
        assert_eq!(sanitize("console.txt"), "console.txt");
    }

    #[test]
    fn never_escapes_the_folder() {
        for bad in ["../../etc/passwd", "..\\..\\x.exe", "..", ".", "/"] {
            let n = pick_name(Some(&format!("attachment; filename=\"{bad}\"")), &url("https://a.example/f"), None);
            assert!(!n.contains('/') && !n.contains('\\') && n != ".." && n != "." && !n.is_empty(), "{bad} -> {n}");
        }
        let n = pick_name(None, &url("https://a.example/a/%2e%2e%2f%2e%2e%2fboot.ini"), None);
        assert!(!n.contains('/') && !n.contains('\\'));
    }

    #[test]
    fn caps_the_length_and_keeps_the_extension() {
        let long = format!("{}.epub", "x".repeat(400));
        let n = sanitize(&long);
        assert_eq!(n.chars().count(), 200);
        assert!(n.ends_with(".epub"));
    }

    #[test]
    fn renames_on_conflict() {
        let taken = |n: &str| n == "file.pdf" || n == "file (2).pdf";
        assert_eq!(unique_name("file.pdf", taken), "file (3).pdf");
        assert_eq!(unique_name("other.pdf", taken), "other.pdf");
        assert_eq!(unique_name("noext", |n| n == "noext"), "noext (2)");
    }
}
