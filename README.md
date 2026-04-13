# EchoScribe Pro by Fumnanya

**A browser-based speech-to-text transcription tool. Speak. See it appear. Copy, download, or keep going.**

🔗 **[Live Demo → fumnanyanketa.github.io/echoscribe](https://fumnanyanketa.github.io/echoscribe/)**

---

## What It Does

EchoScribe Pro turns your voice into text directly in the browser — no account, no upload, no external server. Press Record, start speaking, and your words appear on screen in real time. When you are done, copy the transcript to your clipboard or download it as a file.

It tracks your word count live, supports multiple languages, and runs entirely on your device.

---

## Live Demo

![EchoScribe Pro Screenshot](screenshot.png)

Try it here: **[fumnanyanketa.github.io/echoscribe](https://fumnanyanketa.github.io/echoscribe/)**

**Best used on Chrome or Edge.** Firefox does not support the Web Speech API. Brave users: go to Brave Settings → Privacy and enable Google services.

Quick tip: **Spacebar toggles recording** — no need to reach for the button.

---

## How It Works — Architecture

```
User clicks Record (or presses Spacebar)
        ↓
Browser requests microphone permission
        ↓
Web Speech API processes audio locally
        ↓
Transcript appears in real time on screen
        ↓
User copies, downloads, or clears the text
```

**No external API calls. No data sent to a server. No account required.**

The entire tool runs in the browser using the **Web Speech API** — a built-in browser capability that handles speech recognition on-device or via the browser's own speech engine. This means zero latency from network calls, zero cost per transcription, and zero privacy risk from data leaving your machine.

---

## Key Design Decisions

**Why the Web Speech API instead of a third-party transcription service?**
For a Week 1 build, the goal was to ship a working, deployed tool using only what the browser natively provides. The Web Speech API delivers real-time transcription without an API key, a backend, or a per-request cost. It proves the concept cleanly.

**Why no auto-punctuation in v1?**
Automatic punctuation inference requires either a language model pass-through or a more complex speech processing pipeline — both of which go beyond the scope of a first deployment. Version 1 is intentionally scoped: get speech to text working, deployed, and in users' hands. Punctuation is a v2 feature.

**Why a word count indicator?**
Word count is immediately useful for anyone transcribing meeting notes, dictating drafts, or preparing content. It gives the user a live sense of output without interrupting the flow of speech.

**Why keyboard shortcut for recording?**
Reaching for a mouse while speaking breaks dictation flow. Spacebar toggling keeps the user in the content, not the interface.

---

## Features

| Feature | Detail |
|---------|--------|
| Real-time transcription | Text appears as you speak |
| Live word count | Updates continuously during recording |
| Language selection | Multiple languages via browser dropdown |
| Copy to clipboard | One click — ready to paste anywhere |
| Download transcript | Saves as a text file |
| Clear transcript | Wipe and start again |
| Keyboard shortcut | Spacebar toggles recording on/off |
| Zero backend | No server, no API key, no data storage |

---

## Browser Compatibility

| Browser | Status |
|---------|--------|
| Chrome | ✅ Full support |
| Edge | ✅ Full support |
| Brave | ⚠️ Enable Google services in Privacy settings |
| Firefox | ❌ Web Speech API not supported |
| Safari | ⚠️ Limited support — behaviour may vary |

---

## Run It Locally

```bash
git clone https://github.com/fumnanyanketa/echoscribe.git
cd echoscribe
```

Open `index.html` in Chrome or Edge. No build step, no dependencies, no install required.

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Front end | HTML, CSS, JavaScript |
| Speech engine | Web Speech API (browser-native) |
| Hosting | GitHub Pages |
| Dependencies | None |

---

## What's Next — v2 Ideas

- Auto-punctuation via a language model post-processing pass
- Speaker identification for multi-person transcription
- Direct export to Google Docs
- Confidence highlighting — words the speech engine is uncertain about shown in a different colour

---

## About

Built by **Fumnanya** — AI Architect in training. MBA in Service Design from Aalto University, Helsinki. Transitioning from creative production into AI systems architecture.

EchoScribe Pro is the Week 1 project from the GodTier AI Architect Sprint — a 16-week structured programme building toward the Claude Certified Architect certification. Week 1 goal: get comfortable with the terminal, deploy something real, and ship it publicly.

This is what shipped.

- 🔗 [LinkedIn](https://www.linkedin.com/in/fumnanya-nketa)
- ✍️ [Substack — Transcend](https://substack.com/@fumnanya)
- 💻 [GitHub](https://github.com/fumnanyanketa)

---

*EchoScribe Pro is part of the GodTier AI Architect Sprint — a 16-week structured programme building toward the Claude Certified Architect certification.*
