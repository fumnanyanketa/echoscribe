//! Whisper model registry + first-run download manager. Models are GGML files
//! from the whisper.cpp Hugging Face repo, stored in the OS app-data dir and
//! never bundled in the installer (keeps downloads small and license-clean).

use std::io::Read;
use std::path::PathBuf;

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

const HF_BASE: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// A model the user can choose. `sha256` is optional integrity verification.
struct ModelSpec {
    id: &'static str,
    size: &'static str,
    sha256: Option<&'static str>,
}

const MODELS: &[ModelSpec] = &[
    ModelSpec { id: "tiny.en", size: "75 MB", sha256: None },
    ModelSpec { id: "tiny", size: "75 MB", sha256: None },
    ModelSpec { id: "base.en", size: "142 MB", sha256: None },
    ModelSpec { id: "base", size: "142 MB", sha256: None },
    ModelSpec { id: "small.en", size: "466 MB", sha256: None },
    ModelSpec { id: "small", size: "466 MB", sha256: None },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub size: String,
    pub downloaded: bool,
}

fn models_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    let dir = app.path().app_data_dir()?.join("models");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn filename(id: &str) -> String {
    format!("ggml-{id}.bin")
}

/// Absolute path where a model's file lives (whether or not it exists yet).
pub fn model_path(app: &AppHandle, id: &str) -> anyhow::Result<PathBuf> {
    Ok(models_dir(app)?.join(filename(id)))
}

/// List known models with their on-disk availability.
pub fn list(app: &AppHandle) -> anyhow::Result<Vec<ModelInfo>> {
    let dir = models_dir(app)?;
    Ok(MODELS
        .iter()
        .map(|m| ModelInfo {
            id: m.id.to_string(),
            size: m.size.to_string(),
            downloaded: dir.join(filename(m.id)).exists(),
        })
        .collect())
}

/// Download a model, emitting `model:progress` (0.0–1.0) as it streams.
/// Blocking — call from a background thread / spawn_blocking.
pub fn download(app: &AppHandle, id: &str) -> anyhow::Result<()> {
    let spec = MODELS
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| anyhow::anyhow!("unknown model id: {id}"))?;

    let url = format!("{HF_BASE}/{}", filename(id));
    let dest = model_path(app, id)?;
    let tmp = dest.with_extension("part");

    let client = reqwest::blocking::Client::builder()
        .timeout(None)
        .build()?;
    let mut resp = client.get(&url).send()?.error_for_status()?;
    let total = resp.content_length().unwrap_or(0);

    let mut file = std::fs::File::create(&tmp)?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut buf = [0u8; 64 * 1024];
    let mut last_emit = 0.0f64;

    loop {
        let n = resp.read(&mut buf)?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..n])?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        if total > 0 {
            let frac = downloaded as f64 / total as f64;
            if frac - last_emit >= 0.01 {
                last_emit = frac;
                let _ = app.emit("model:progress", frac);
            }
        }
    }
    drop(file);

    if let Some(expected) = spec.sha256 {
        let actual = hex::encode(hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = std::fs::remove_file(&tmp);
            return Err(anyhow::anyhow!(
                "checksum mismatch for {id}: expected {expected}, got {actual}"
            ));
        }
    }

    std::fs::rename(&tmp, &dest)?;
    let _ = app.emit("model:progress", 1.0f64);
    Ok(())
}
