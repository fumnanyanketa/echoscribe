//! Shared application state, held in Tauri's managed state and accessed from
//! commands, the hotkey handler, and the audio/transcription threads.

use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use whisper_rs::WhisperContext;

use crate::config::AppConfig;

/// Dictation lifecycle. Serialized lowercase to match the TS `DictationState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DictationState {
    Idle,
    Listening,
    Transcribing,
}

pub struct AppState {
    /// True while the microphone capture thread should keep running.
    pub recording: Arc<AtomicBool>,
    /// Native-rate mono samples accumulated during the current utterance.
    pub samples: Arc<Mutex<Vec<f32>>>,
    /// Sample rate of the active input device (Hz).
    pub input_rate: Arc<AtomicU32>,
    /// Persisted user settings.
    pub config: Mutex<AppConfig>,
    /// Resident Whisper context, keyed by the loaded model path so we only
    /// reload when the user switches models. `WhisperContext` is Send+Sync.
    pub whisper: Mutex<Option<(String, WhisperContext)>>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            recording: Arc::new(AtomicBool::new(false)),
            samples: Arc::new(Mutex::new(Vec::new())),
            input_rate: Arc::new(AtomicU32::new(16_000)),
            config: Mutex::new(config),
            whisper: Mutex::new(None),
        }
    }
}
