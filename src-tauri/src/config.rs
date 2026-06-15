//! Persisted user settings. Stored as JSON in the OS app-data dir so it
//! survives restarts. Field names are camelCase to match the TS `AppConfig`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    /// Whisper model id, e.g. "base.en".
    pub model: String,
    /// Language hint ("auto" for detection, or a code like "en").
    pub language: String,
    /// Global hotkey accelerator, e.g. "CmdOrCtrl+Space".
    pub hotkey: String,
    /// "hold" = push-to-talk, "toggle" = tap to start/stop.
    pub hotkey_mode: String,
    /// "paste" = clipboard + Cmd/Ctrl+V, "type" = direct keystrokes.
    pub output_mode: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model: "base.en".into(),
            language: "auto".into(),
            hotkey: "CmdOrCtrl+Space".into(),
            hotkey_mode: "hold".into(),
            output_mode: "paste".into(),
        }
    }
}

fn config_path(app: &AppHandle) -> anyhow::Result<PathBuf> {
    let dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("config.json"))
}

/// Load config from disk, falling back to defaults on any error.
pub fn load(app: &AppHandle) -> AppConfig {
    config_path(app)
        .and_then(|p| Ok(std::fs::read_to_string(p)?))
        .and_then(|s| Ok(serde_json::from_str(&s)?))
        .unwrap_or_default()
}

/// Persist config to disk.
pub fn save(app: &AppHandle, config: &AppConfig) -> anyhow::Result<()> {
    let path = config_path(app)?;
    std::fs::write(path, serde_json::to_string_pretty(config)?)?;
    Ok(())
}
