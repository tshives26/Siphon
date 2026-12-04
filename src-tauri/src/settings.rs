//! User settings, kept in `settings.json` through tauri-plugin-store.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;

const FILE: &str = "settings.json";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub download_dir: String,
    pub max_concurrent: u32,
    pub speed_limit_kbps: u64,
    pub retries: u32,
    pub on_conflict: String,
    pub convert_epub: bool,
    pub theme: String,
    pub notify_on_complete: bool,
    pub resume_on_launch: bool,
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: String::new(),
            max_concurrent: 3,
            speed_limit_kbps: 0,
            retries: 3,
            on_conflict: "rename".into(),
            convert_epub: true,
            theme: "auto".into(),
            notify_on_complete: true,
            resume_on_launch: false,
            check_updates: true,
        }
    }
}

impl Settings {
    /// Forces every value into its allowed range.
    pub fn clean(mut self, fallback_dir: &str) -> Self {
        self.max_concurrent = self.max_concurrent.clamp(1, 8);
        self.retries = self.retries.min(10);
        self.speed_limit_kbps = self.speed_limit_kbps.min(10_000_000);
        if !matches!(self.on_conflict.as_str(), "rename" | "skip" | "overwrite") {
            self.on_conflict = "rename".into();
        }
        if !matches!(self.theme.as_str(), "light" | "dark" | "auto") {
            self.theme = "auto".into();
        }
        if self.download_dir.trim().is_empty() {
            self.download_dir = fallback_dir.to_string();
        }
        self
    }
}

/// The system Downloads folder, in a `Siphon` subfolder.
pub fn default_dir(app: &AppHandle) -> String {
    let base = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    base.join("Siphon").to_string_lossy().into_owned()
}

pub fn load(app: &AppHandle) -> Settings {
    let fallback = default_dir(app);
    let mut map = match serde_json::to_value(Settings::default()) {
        Ok(Value::Object(m)) => m,
        _ => return Settings::default().clean(&fallback),
    };
    if let Ok(store) = app.store(FILE) {
        let keys: Vec<String> = map.keys().cloned().collect();
        for key in keys {
            if let Some(v) = store.get(&key) {
                map.insert(key, v);
            }
        }
    }
    serde_json::from_value::<Settings>(Value::Object(map))
        .unwrap_or_default()
        .clean(&fallback)
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let store = app.store(FILE).map_err(|e| e.to_string())?;
    if let Ok(Value::Object(map)) = serde_json::to_value(settings) {
        for (k, v) in map {
            store.set(k, v);
        }
    }
    store.save().map_err(|e| e.to_string())
}
