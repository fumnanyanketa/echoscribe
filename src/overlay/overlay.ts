/*
 * Overlay window controller. The pill is a thin view: all state and audio
 * levels are pushed from the Rust backend over Tauri events. The only thing
 * the renderer drives is the visual reaction (waveform bar heights, status).
 */
import {
  onAudioLevel,
  onStateChanged,
  toggleDictation,
  type DictationState,
} from "../shared/ipc";

const pill = document.getElementById("pill")!;
const hintLabel = document.getElementById("hint-label")!;
const bars = Array.from(
  document.querySelectorAll<HTMLElement>(".wave-bar")
);

const STATE_LABEL: Record<DictationState, string> = {
  idle: "Ready",
  listening: "Listening…",
  transcribing: "Transcribing…",
};

let currentState: DictationState = "idle";

function applyState(state: DictationState) {
  currentState = state;
  pill.classList.toggle("recording", state === "listening");
  pill.classList.toggle("transcribing", state === "transcribing");
  hintLabel.textContent = STATE_LABEL[state];
  if (state !== "listening") flattenBars();
}

/** Map an RMS level (0..1) to staggered bar heights for an organic look. */
function renderLevel(level: number) {
  if (currentState !== "listening") return;
  const peak = Math.min(1, level * 3); // amplify quiet speech
  bars.forEach((bar, i) => {
    // Center bars react strongest; edges are damped.
    const distanceFromCenter = Math.abs(i - (bars.length - 1) / 2);
    const damp = 1 - distanceFromCenter / bars.length;
    const jitter = 0.7 + Math.random() * 0.3;
    const height = 4 + peak * 22 * damp * jitter;
    bar.style.height = `${height.toFixed(1)}px`;
  });
}

function flattenBars() {
  bars.forEach((bar) => (bar.style.height = "6px"));
}

// Double-click the pill to toggle dictation (in addition to the global hotkey).
pill.addEventListener("dblclick", () => {
  void toggleDictation();
});

void onStateChanged(applyState);
void onAudioLevel(renderLevel);
