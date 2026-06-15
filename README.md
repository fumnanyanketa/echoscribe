# EchoScribe by Fumnanya

**A system-wide, fully-local dictation app. Hold a hotkey, speak, and your
words are typed into whatever app you're focused on — all on-device, nothing
sent to the cloud.**

EchoScribe V2 is a desktop reimagining of the original browser tool, inspired
by apps like Wispr Flow: a small floating widget follows you across every app,
listens on a global hotkey, transcribes locally with Whisper, and injects the
text straight into the focused field.

> Looking for the original browser version? See **[V1](#v1--the-browser-tool)**
> below — it still lives in `index.html` and on GitHub Pages.

---

## What V2 Does

- **Floating overlay** — a frameless, always-on-top, draggable pill with a live
  waveform that reacts to your voice. Click-through when idle so it never gets
  in the way.
- **Global hotkey** — push-to-talk (hold) or toggle (tap). Works while any app
  is focused.
- **Local Whisper** — transcription runs entirely on your machine via
  [`whisper.cpp`](https://github.com/ggerganov/whisper.cpp). No API keys, no
  per-use cost, no audio ever leaves your device.
- **Auto-typing** — the transcript is delivered into the focused app, either by
  clipboard-paste (default, fast and unicode-safe) or direct keystrokes.
- **Settings window** — pick your model, language, hotkey, and output mode;
  download models on first run.
- **System tray** — toggle dictation, open settings, quit.

---

## Architecture

EchoScribe V2 is a **Tauri 2** app. All the OS-level work lives in a small Rust
backend; the two webview windows (overlay + settings) are thin views driven by
Tauri events.

```
[hotkey down] → cpal mic capture (native rate, f32)
   → resample to 16 kHz mono (linear)
   → buffer  ──(RMS levels ~30 fps)──▶ overlay waveform   (event "audio:level")
[hotkey up] → whisper-rs transcribe (background thread)
   → text → enigo types into focused app (clipboard-paste by default)
        └─▶ settings transcript view                      (event "transcript:final")
```

Audio is captured in Rust (not the webview) so it works reliably across
platforms, including Linux where WebKitGTK's `getUserMedia` is unreliable.

| Concern        | Implementation |
|----------------|----------------|
| Framework      | Tauri 2 + Vite (multi-window) |
| Whisper        | `whisper-rs` (whisper.cpp bindings); Metal accel on macOS |
| Mic capture    | `cpal` (CoreAudio / WASAPI / ALSA-Pulse) |
| Resampling     | linear, `src-tauri/src/audio.rs` |
| Global hotkey  | `tauri-plugin-global-shortcut` (key down + up) |
| Auto-typing    | `enigo` + `arboard` clipboard |
| Config         | JSON in the OS app-config dir |

### Project layout

```
src/                  frontend (webview)
  overlay/            the floating pill + reactive waveform
  settings/           model picker, hotkey, language, transcript scratchpad
  shared/             theme.css (design tokens), ipc.ts, ui.ts
src-tauri/src/
  lib.rs              app bootstrap, commands, tray, hotkey handler, control flow
  audio.rs            cpal capture + resampling
  whisper.rs          whisper-rs model load + transcription
  typing.rs           enigo keystroke / clipboard-paste output
  models.rs           model registry + first-run download
  config.rs           persisted settings
  state.rs            shared app state
index.html            V1 (kept as the GitHub Pages landing page)
```

---

## Prerequisites

- **[Rust](https://rustup.rs/)** (stable) and **[Node.js](https://nodejs.org/)** 18+
- A C/C++ toolchain (whisper.cpp compiles from source): Xcode CLT (macOS),
  MSVC Build Tools (Windows), or `gcc`/`clang` (Linux)
- **Linux system libraries:**
  ```bash
  sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev \
    libayatana-appindicator3-dev librsvg2-dev libxdo-dev libasound2-dev
  ```

---

## Run It Locally

```bash
npm install
npm run tauri dev      # launches the overlay + tray in dev mode
```

On first launch, open **Settings** (from the tray) and download a model
(default `base.en`, ~142 MB). Then hold your hotkey (default `Ctrl/Cmd+Space`),
speak, and release.

### Build a distributable

```bash
npm run tauri build    # produces .dmg/.app, .msi/NSIS, or .AppImage/.deb
```

### Tests

```bash
npm test                       # frontend unit tests (Vitest)
cd src-tauri && cargo test     # Rust unit tests (resampling, etc.)
```

---

## Permissions & Platform Notes

- **macOS** — needs **Accessibility** (to inject keystrokes) and **Microphone**
  permissions in System Settings. The app will prompt; grant both. For
  distribution, the app must be signed and notarized for permissions to persist.
- **Windows** — works without special permission for normal apps; injecting into
  elevated/admin windows is blocked by the OS.
- **Linux** — supported under **X11**. **Wayland** does not expose a standard
  global keystroke-injection or global-hotkey API, so auto-typing is best-effort
  there (clipboard-paste may still work; consider `ydotool`).

## Status & Roadmap

This is the **Phase 1 vertical slice**: tray + overlay + push-to-talk hotkey +
record-then-transcribe + auto-type. Planned next:

- Model download manager polish + per-language `.en` selection
- Near-live transcription via voice-activity-detection chunking
- Start-at-login, auto-update, code signing & notarization
- Transcript history

---

## V1 — The Browser Tool

The original EchoScribe Pro is a single-file, zero-dependency browser app using
the **Web Speech API**. It still works and is deployed on GitHub Pages.

🔗 **[Live Demo → fumnanyanketa.github.io/echoscribe](https://fumnanyanketa.github.io/echoscribe/)**

![EchoScribe Pro Screenshot](screenshot.png)

Open `index.html` in Chrome or Edge — no build step. **Spacebar toggles
recording.** Firefox is unsupported (no Web Speech API); Brave users must enable
Google services under Privacy settings. V2 reuses V1's visual design system
(the dark glassmorphic theme, waveform, and toast) in `src/shared/theme.css`.

---

## About

Built by **Fumnanya** — AI Architect in training. MBA in Service Design from
Aalto University, Helsinki. Transitioning from creative production into AI
systems architecture.

EchoScribe began as the Week 1 project from the GodTier AI Architect Sprint — a
16-week structured programme building toward the Claude Certified Architect
certification. V2 takes it from a browser demo to a real cross-platform,
privacy-first desktop app.

- 🔗 [LinkedIn](https://www.linkedin.com/in/fumnanya-nketa)
- ✍️ [Substack — Transcend](https://substack.com/@fumnanya)
- 💻 [GitHub](https://github.com/fumnanyanketa)
