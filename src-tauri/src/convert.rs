//! EPUB to KEPUB through the bundled kepubify helper.

use crate::engine::Engine;
use crate::naming;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri_plugin_shell::ShellExt;

const LIMIT: Duration = Duration::from_secs(15 * 60);

/// True for `book.epub`, false for `book.kepub.epub` and everything else.
pub fn wants_conversion(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name.ends_with(".epub") && !name.ends_with(".kepub.epub")
}

/// `book.epub` becomes `book.kepub.epub` in the same folder.
pub fn kepub_name(name: &str) -> String {
    let stem = &name[..name.len().saturating_sub(".epub".len())];
    format!("{stem}.kepub.epub")
}

/// Converts `src`. On success the original is deleted and the new path returned.
/// On failure the original is left alone.
pub async fn to_kepub(engine: &Engine, src: &Path, overwrite: bool) -> Result<PathBuf, String> {
    let _slot = engine.convert_slots.acquire().await.map_err(|e| e.to_string())?;
    let dir = src.parent().ok_or("no folder")?;
    let name = src.file_name().ok_or("no name")?.to_string_lossy();
    let wanted = kepub_name(&name);
    let out_name = if overwrite { wanted } else { naming::unique_name(&wanted, |n| dir.join(n).exists()) };
    let out = dir.join(out_name);

    if overwrite {
        let _ = tokio::fs::remove_file(&out).await;
    }
    let command = engine
        .app
        .shell()
        .sidecar("kepubify")
        .map_err(|e| e.to_string())?
        .args([OsStr::new("-o"), out.as_os_str(), src.as_os_str()]);
    let result = tokio::time::timeout(LIMIT, command.output()).await;

    let ok = matches!(&result, Ok(Ok(o)) if o.status.success()) && out.is_file();
    if ok {
        let _ = tokio::fs::remove_file(src).await;
        Ok(out)
    } else {
        let _ = tokio::fs::remove_file(&out).await;
        Err(match result {
            Ok(Ok(o)) => String::from_utf8_lossy(&o.stderr).into_owned(),
            Ok(Err(e)) => e.to_string(),
            Err(_) => "timed out".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_epubs_convert() {
        assert!(wants_conversion(Path::new("a/Book.EPUB")));
        assert!(wants_conversion(Path::new("book.epub")));
        assert!(!wants_conversion(Path::new("book.kepub.epub")));
        assert!(!wants_conversion(Path::new("book.KEPUB.EPUB")));
        assert!(!wants_conversion(Path::new("book.pdf")));
    }

    #[test]
    fn output_name() {
        assert_eq!(kepub_name("book.epub"), "book.kepub.epub");
        assert_eq!(kepub_name("My Book.EPUB"), "My Book.kepub.epub");
    }
}
