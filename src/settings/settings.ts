/*
 * Settings window controller. Loads config + models from Rust, binds the
 * controls, and mirrors live dictation state into the transcript scratchpad.
 * Copy/download/clear behavior is ported from V1 index.html.
 */
import {
  downloadModel,
  getConfig,
  listModels,
  onAudioLevel,
  onModelProgress,
  onStateChanged,
  onTranscriptFinal,
  setConfig,
  toggleDictation,
  type AppConfig,
  type DictationState,
} from "../shared/ipc";
import { appendTranscript, formatWordCount, showToast } from "../shared/ui";

const $ = <T extends HTMLElement>(id: string) =>
  document.getElementById(id) as T;

const textarea = $<HTMLTextAreaElement>("transcription-area");
const interimEl = $("interim-text");
const statusBadge = $("status-badge");
const statusText = $("status-text");
const recordBtn = $("record-btn");
const recordLabel = $("record-label");
const waveform = $("waveform");
const wordCountEl = $("word-count");
const toast = $("toast");

const modelSelect = $<HTMLSelectElement>("model-select");
const downloadModelBtn = $("download-model-btn");
const modelProgress = $("model-progress");
const modelProgressBar = $("model-progress-bar");
const langSelect = $<HTMLSelectElement>("lang-select");
const hotkeyInput = $<HTMLInputElement>("hotkey-input");
const hotkeyMode = $<HTMLSelectElement>("hotkey-mode");
const outputMode = $<HTMLSelectElement>("output-mode");

const bars = Array.from(document.querySelectorAll<HTMLElement>(".wave-bar"));

function updateWordCount() {
  wordCountEl.textContent = formatWordCount(textarea.value);
}

function applyState(state: DictationState) {
  const recording = state === "listening";
  statusBadge.classList.toggle("recording", recording);
  recordBtn.classList.toggle("recording", recording);
  statusText.textContent =
    state === "listening"
      ? "Listening"
      : state === "transcribing"
        ? "Transcribing"
        : "Ready";
  recordLabel.textContent = recording ? "Stop" : "Record";
  waveform.style.opacity = recording ? "1" : "0";
  if (!recording) bars.forEach((b) => (b.style.height = "6px"));
}

function renderLevel(level: number) {
  const peak = Math.min(1, level * 3);
  bars.forEach((bar) => {
    const jitter = 0.7 + Math.random() * 0.3;
    bar.style.height = `${(4 + peak * 18 * jitter).toFixed(1)}px`;
  });
}

// ---- Config <-> UI ----

async function loadConfig() {
  const cfg = await getConfig();
  langSelect.value = cfg.language;
  hotkeyInput.value = cfg.hotkey;
  hotkeyMode.value = cfg.hotkeyMode;
  outputMode.value = cfg.outputMode;
  await refreshModels(cfg.model);
}

function currentConfig(): AppConfig {
  return {
    model: modelSelect.value,
    language: langSelect.value,
    hotkey: hotkeyInput.value.trim(),
    hotkeyMode: hotkeyMode.value as AppConfig["hotkeyMode"],
    outputMode: outputMode.value as AppConfig["outputMode"],
  };
}

async function saveConfig() {
  try {
    await setConfig(currentConfig());
    showToast(toast, "Settings saved.", "success");
  } catch (e) {
    showToast(toast, `Could not save: ${e}`, "error");
  }
}

async function refreshModels(selected?: string) {
  const models = await listModels();
  modelSelect.innerHTML = "";
  for (const m of models) {
    const opt = document.createElement("option");
    opt.value = m.id;
    opt.textContent = `${m.id} — ${m.size}${m.downloaded ? " ✓" : ""}`;
    modelSelect.appendChild(opt);
  }
  if (selected) modelSelect.value = selected;
}

// ---- Wire controls ----

[langSelect, hotkeyMode, outputMode, modelSelect].forEach((el) =>
  el.addEventListener("change", saveConfig)
);
hotkeyInput.addEventListener("change", saveConfig);

recordBtn.addEventListener("click", () => void toggleDictation());

downloadModelBtn.addEventListener("click", async () => {
  modelProgress.hidden = false;
  try {
    await downloadModel(modelSelect.value);
    showToast(toast, "Model downloaded.", "success");
    await refreshModels(modelSelect.value);
  } catch (e) {
    showToast(toast, `Download failed: ${e}`, "error");
  } finally {
    modelProgress.hidden = true;
    modelProgressBar.style.width = "0%";
  }
});

$("copy-btn").addEventListener("click", () => {
  const text = textarea.value.trim();
  if (!text) return showToast(toast, "Nothing to copy yet.");
  navigator.clipboard
    .writeText(text)
    .then(() => showToast(toast, "Copied.", "success"))
    .catch(() => showToast(toast, "Could not copy.", "error"));
});

$("clear-btn").addEventListener("click", () => {
  if (!textarea.value.trim()) return;
  textarea.value = "";
  interimEl.textContent = "";
  updateWordCount();
  showToast(toast, "Cleared.");
});

$("download-btn").addEventListener("click", () => {
  const text = textarea.value.trim();
  if (!text) return showToast(toast, "Nothing to download yet.");
  const blob = new Blob([text], { type: "text/plain" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `echoscribe-${new Date().toISOString().slice(0, 10)}.txt`;
  a.click();
  URL.revokeObjectURL(url);
  showToast(toast, "Downloaded.", "success");
});

textarea.addEventListener("input", updateWordCount);

// ---- Live events from Rust ----

void onStateChanged(applyState);
void onAudioLevel(renderLevel);
void onModelProgress((f) => {
  modelProgressBar.style.width = `${(f * 100).toFixed(0)}%`;
});
void onTranscriptFinal((text) => {
  textarea.value = appendTranscript(textarea.value, text);
  textarea.scrollTop = textarea.scrollHeight;
  interimEl.textContent = "";
  updateWordCount();
});

void loadConfig();
