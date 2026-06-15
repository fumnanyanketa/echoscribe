//! EchoScribe V2 — system-wide, fully-local dictation.
//!
//! Architecture: audio capture, Whisper inference, and keystroke injection all
//! live here in the Rust backend. The two webview windows (overlay + settings)
//! are thin views driven by Tauri events. The global hotkey starts/stops a
//! recording; on stop we resample the buffered audio, run Whisper, type the
//! result into the focused app, and mirror the text to the settings window.

mod audio;
mod config;
mod models;
mod state;
mod typing;
mod whisper;

use std::str::FromStr;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{
    Builder as GlobalShortcutBuilder, GlobalShortcutExt, Shortcut, ShortcutState,
};

use config::AppConfig;
use models::ModelInfo;
use state::{AppState, DictationState};

// ---- Dictation control ----

fn set_state(app: &AppHandle, dictation_state: DictationState) {
    let _ = app.emit("state:changed", dictation_state);
}

/// Begin capturing audio (idempotent).
fn begin(app: &AppHandle) {
    let st = app.state::<AppState>();
    if st.recording.swap(true, Ordering::SeqCst) {
        return; // already recording
    }
    if let Ok(mut buf) = st.samples.lock() {
        buf.clear();
    }
    set_state(app, DictationState::Listening);
    audio::start_capture(
        app.clone(),
        st.samples.clone(),
        st.input_rate.clone(),
        st.recording.clone(),
    );
}

/// Stop capturing and kick off transcription + delivery on a worker thread.
fn end(app: &AppHandle) {
    let st = app.state::<AppState>();
    if !st.recording.swap(false, Ordering::SeqCst) {
        return; // wasn't recording
    }
    set_state(app, DictationState::Transcribing);

    let app = app.clone();
    std::thread::spawn(move || {
        // Let the capture thread flush its final buffer.
        std::thread::sleep(Duration::from_millis(80));
        if let Err(e) = transcribe_and_deliver(&app) {
            eprintln!("[dictation] {e:#}");
        }
        set_state(&app, DictationState::Idle);
    });
}

fn toggle(app: &AppHandle) {
    let recording = app.state::<AppState>().recording.load(Ordering::SeqCst);
    if recording {
        end(app);
    } else {
        begin(app);
    }
}

fn transcribe_and_deliver(app: &AppHandle) -> anyhow::Result<()> {
    let st = app.state::<AppState>();
    let native = st.samples.lock().unwrap().clone();
    if native.is_empty() {
        return Ok(());
    }
    let in_rate = st.input_rate.load(Ordering::Relaxed);
    let (model, language, output_mode) = {
        let c = st.config.lock().unwrap();
        (c.model.clone(), c.language.clone(), c.output_mode.clone())
    };

    let samples = audio::resample_to_16k(&native, in_rate);
    let path = models::model_path(app, &model)?;
    if !path.exists() {
        return Err(anyhow::anyhow!(
            "model '{model}' is not downloaded — open Settings to download it"
        ));
    }
    let path_str = path.to_string_lossy().to_string();

    let text = {
        let mut guard = st.whisper.lock().unwrap();
        let need_reload = match guard.as_ref() {
            Some((loaded, _)) => loaded != &path_str,
            None => true,
        };
        if need_reload {
            *guard = Some((path_str.clone(), whisper::load_context(&path_str)?));
        }
        let ctx = &guard.as_ref().unwrap().1;
        whisper::transcribe(ctx, &samples, &language)?
    };

    if text.is_empty() {
        return Ok(());
    }
    let _ = app.emit("transcript:final", serde_json::json!({ "text": text }));
    typing::deliver(&text, &output_mode)?;
    Ok(())
}

// ---- Windows / hotkey ----

fn show_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn register_hotkey(app: &AppHandle, accelerator: &str) -> anyhow::Result<()> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let shortcut = Shortcut::from_str(accelerator)
        .map_err(|e| anyhow::anyhow!("invalid hotkey '{accelerator}': {e:?}"))?;
    gs.register(shortcut)?;
    Ok(())
}

// ---- Commands ----

#[tauri::command]
fn toggle_dictation(app: AppHandle) {
    toggle(&app);
}

#[tauri::command]
fn start_dictation(app: AppHandle) {
    begin(&app);
}

#[tauri::command]
fn stop_dictation(app: AppHandle) {
    end(&app);
}

#[tauri::command]
fn get_config(state: State<AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn set_config(app: AppHandle, state: State<AppState>, config: AppConfig) -> Result<(), String> {
    let old_hotkey = state.config.lock().unwrap().hotkey.clone();
    *state.config.lock().unwrap() = config.clone();
    config::save(&app, &config).map_err(|e| e.to_string())?;
    if config.hotkey != old_hotkey {
        register_hotkey(&app, &config.hotkey).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn list_models(app: AppHandle) -> Result<Vec<ModelInfo>, String> {
    models::list(&app).map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_model(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || models::download(&app, &id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn transcribe_test(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || -> anyhow::Result<String> {
        let st = app.state::<AppState>();
        let (model, language) = {
            let c = st.config.lock().unwrap();
            (c.model.clone(), c.language.clone())
        };
        let path = models::model_path(&app, &model)?;
        if !path.exists() {
            anyhow::bail!("model '{model}' is not downloaded");
        }
        let path_str = path.to_string_lossy().to_string();
        let mut guard = st.whisper.lock().unwrap();
        if guard.as_ref().map(|(p, _)| p != &path_str).unwrap_or(true) {
            *guard = Some((path_str.clone(), whisper::load_context(&path_str)?));
        }
        let ctx = &guard.as_ref().unwrap().1;
        let silence = vec![0.0f32; audio::TARGET_RATE as usize];
        let text = whisper::transcribe(ctx, &silence, &language)?;
        Ok(if text.is_empty() {
            "Model loaded OK (no speech in test clip).".into()
        } else {
            text
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_settings(&app);
}

// ---- App bootstrap ----

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            GlobalShortcutBuilder::new()
                .with_handler(|app, _shortcut, event| {
                    let mode = app
                        .state::<AppState>()
                        .config
                        .lock()
                        .unwrap()
                        .hotkey_mode
                        .clone();
                    if mode == "toggle" {
                        if event.state == ShortcutState::Pressed {
                            toggle(app);
                        }
                    } else {
                        // push-to-talk (hold)
                        match event.state {
                            ShortcutState::Pressed => begin(app),
                            ShortcutState::Released => end(app),
                        }
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            toggle_dictation,
            start_dictation,
            stop_dictation,
            get_config,
            set_config,
            list_models,
            download_model,
            transcribe_test,
            open_settings,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            // Load persisted config and put it in managed state.
            let cfg = config::load(&handle);
            let hotkey = cfg.hotkey.clone();
            app.manage(AppState::new(cfg));

            // Tray-resident app: don't show a dock icon on macOS.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // System tray with a minimal menu.
            let toggle_item =
                MenuItem::with_id(&handle, "toggle", "Toggle dictation", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(&handle, "settings", "Settings…", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(&handle, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(&handle, &[&toggle_item, &settings_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle(app),
                    "settings" => show_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(&handle)?;

            // Register the configured global hotkey.
            if let Err(e) = register_hotkey(&handle, &hotkey) {
                eprintln!("[hotkey] {e:#}");
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running EchoScribe");
}
