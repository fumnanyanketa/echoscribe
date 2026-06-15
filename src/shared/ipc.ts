/*
 * Typed wrappers over the Tauri command/event bridge, shared by both windows.
 * Command + event names here must match the Rust backend (src-tauri/src/*).
 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Dictation lifecycle, mirrored from Rust `state::DictationState`. */
export type DictationState = "idle" | "listening" | "transcribing";

export interface AppConfig {
  /** Whisper model id, e.g. "base.en". */
  model: string;
  /** BCP-47 language hint, e.g. "en" or "auto". */
  language: string;
  /** Global hotkey accelerator, e.g. "CmdOrCtrl+Space". */
  hotkey: string;
  /** "hold" = push-to-talk, "toggle" = tap to start/stop. */
  hotkeyMode: "hold" | "toggle";
  /** "paste" = clipboard + Cmd/Ctrl+V, "type" = direct keystrokes. */
  outputMode: "paste" | "type";
}

export interface ModelInfo {
  id: string;
  /** Human-readable size, e.g. "74 MB". */
  size: string;
  downloaded: boolean;
}

export interface TranscriptPayload {
  text: string;
}

// ---- Commands (renderer -> Rust) ----

export const toggleDictation = () => invoke<void>("toggle_dictation");
export const startDictation = () => invoke<void>("start_dictation");
export const stopDictation = () => invoke<void>("stop_dictation");

export const getConfig = () => invoke<AppConfig>("get_config");
export const setConfig = (config: AppConfig) =>
  invoke<void>("set_config", { config });

export const listModels = () => invoke<ModelInfo[]>("list_models");
export const downloadModel = (id: string) =>
  invoke<void>("download_model", { id });
export const transcribeTest = () => invoke<string>("transcribe_test");

export const openSettings = () => invoke<void>("open_settings");

// ---- Events (Rust -> renderer) ----

/** Live microphone RMS level (0.0–1.0), ~30 fps, for the reactive waveform. */
export const onAudioLevel = (cb: (level: number) => void): Promise<UnlistenFn> =>
  listen<number>("audio:level", (e) => cb(e.payload));

export const onStateChanged = (
  cb: (state: DictationState) => void
): Promise<UnlistenFn> =>
  listen<DictationState>("state:changed", (e) => cb(e.payload));

export const onTranscriptFinal = (
  cb: (text: string) => void
): Promise<UnlistenFn> =>
  listen<TranscriptPayload>("transcript:final", (e) => cb(e.payload.text));

export const onModelProgress = (
  cb: (fraction: number) => void
): Promise<UnlistenFn> =>
  listen<number>("model:progress", (e) => cb(e.payload));
