//! The functions the interface can call.

use crate::engine::{AddResult, Engine, Item, State as ItemState};
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

type Core<'a> = State<'a, Arc<Engine>>;

const MAX_IMPORT: u64 = 64 * 1024 * 1024;

#[tauri::command]
pub async fn add_links(core: Core<'_>, text: String) -> Result<AddResult, String> {
    core.add_links(&text, false)
}

#[tauri::command]
pub async fn import_file(core: Core<'_>, path: String) -> Result<AddResult, String> {
    let path = PathBuf::from(path);
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext != "txt" && ext != "csv" {
        return Err("Only .txt and .csv lists can be imported".into());
    }
    let meta = tokio::fs::metadata(&path).await.map_err(|_| "That file could not be read".to_string())?;
    if meta.len() > MAX_IMPORT {
        return Err("That list is too large".into());
    }
    let bytes = tokio::fs::read(&path).await.map_err(|_| "That file could not be read".to_string())?;
    core.add_links(&String::from_utf8_lossy(&bytes), ext == "csv")
}

#[tauri::command]
pub async fn get_queue(core: Core<'_>) -> Result<Vec<Item>, String> {
    Ok(core.queue())
}

#[tauri::command]
pub async fn pause(core: Core<'_>, id: i64) -> Result<(), String> {
    core.pause(id);
    Ok(())
}

#[tauri::command]
pub async fn resume(core: Core<'_>, id: i64) -> Result<(), String> {
    core.resume(id);
    Ok(())
}

#[tauri::command]
pub async fn cancel(core: Core<'_>, id: i64) -> Result<(), String> {
    core.cancel(id);
    Ok(())
}

#[tauri::command]
pub async fn retry(core: Core<'_>, id: i64) -> Result<(), String> {
    core.retry(id);
    Ok(())
}

#[tauri::command]
pub async fn pause_all(core: Core<'_>) -> Result<(), String> {
    core.pause_all();
    Ok(())
}

#[tauri::command]
pub async fn resume_all(core: Core<'_>) -> Result<(), String> {
    core.resume_all();
    Ok(())
}

#[tauri::command]
pub async fn retry_failed(core: Core<'_>) -> Result<(), String> {
    core.retry_failed();
    Ok(())
}

#[tauri::command]
pub async fn cancel_all(core: Core<'_>) -> Result<(), String> {
    core.cancel_all();
    Ok(())
}

#[tauri::command]
pub async fn clear_completed(core: Core<'_>) -> Result<(), String> {
    core.clear_completed();
    Ok(())
}

#[tauri::command]
pub async fn get_settings(core: Core<'_>) -> Result<Settings, String> {
    Ok(core.settings())
}

#[tauri::command]
pub async fn set_settings(core: Core<'_>, settings: Settings) -> Result<Settings, String> {
    core.set_settings(settings)
}

#[tauri::command]
pub async fn pick_folder(app: AppHandle, core: Core<'_>) -> Result<Option<String>, String> {
    let current = core.settings().download_dir;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app.dialog().file().set_title("Choose where downloads are saved");
        if Path::new(&current).is_dir() {
            dialog = dialog.set_directory(&current);
        }
        dialog.blocking_pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
}

#[tauri::command]
pub async fn reveal_in_folder(core: Core<'_>, id: i64) -> Result<(), String> {
    let item = core.item(id).ok_or("That file is no longer in the list")?;
    let path = item.dest_path.filter(|_| item.state == ItemState::Done).map(PathBuf::from);
    match path {
        Some(p) if p.exists() => reveal(&p),
        _ => open_folder(Path::new(&core.settings().download_dir)),
    }
}

#[tauri::command]
pub async fn open_download_folder(core: Core<'_>) -> Result<(), String> {
    let dir = PathBuf::from(core.settings().download_dir);
    std::fs::create_dir_all(&dir).map_err(|_| "The download folder could not be opened".to_string())?;
    open_folder(&dir)
}

/// Opens a web page in the default browser. Only http and https are allowed.
#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|_| "Not a web address".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Not a web address".into());
    }
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", parsed.as_str()]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(parsed.as_str());
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(parsed.as_str());
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn reveal(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("explorer");
        c.raw_arg(format!("/select,\"{}\"", path.display()));
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg("-R").arg(path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(path.parent().unwrap_or(path));
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn open_folder(dir: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let program = "xdg-open";
    Command::new(program).arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}
