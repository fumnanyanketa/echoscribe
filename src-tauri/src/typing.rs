//! Delivers transcribed text into the currently focused application.
//!
//! Two strategies (selectable in settings):
//!   - "paste": stash the clipboard, set our text, synthesize Cmd/Ctrl+V,
//!     then restore the clipboard. Fast and unicode-safe; default.
//!   - "type": send the text as direct keystrokes via enigo.
//!
//! Permissions: macOS requires Accessibility (to inject input) and the
//! clipboard/paste path also needs the app to be allowed to control the
//! computer. On Linux this works under X11; Wayland is best-effort.

use std::thread::sleep;
use std::time::Duration;

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Deliver `text` using the given output mode ("paste" or "type").
pub fn deliver(text: &str, mode: &str) -> anyhow::Result<()> {
    if text.is_empty() {
        return Ok(());
    }
    match mode {
        "type" => type_text(text),
        _ => paste_text(text),
    }
}

fn type_text(text: &str) -> anyhow::Result<()> {
    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("enigo init: {e:?}"))?;
    enigo
        .text(text)
        .map_err(|e| anyhow::anyhow!("enigo type: {e:?}"))?;
    Ok(())
}

fn paste_text(text: &str) -> anyhow::Result<()> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| anyhow::anyhow!("clipboard open: {e:?}"))?;
    let previous = clipboard.get_text().ok();

    clipboard
        .set_text(text.to_owned())
        .map_err(|e| anyhow::anyhow!("clipboard set: {e:?}"))?;
    // Give the OS a moment to register the new clipboard contents.
    sleep(Duration::from_millis(40));

    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("enigo init: {e:?}"))?;
    let modifier = if cfg!(target_os = "macos") {
        Key::Meta
    } else {
        Key::Control
    };
    enigo
        .key(modifier, Direction::Press)
        .map_err(|e| anyhow::anyhow!("enigo modifier: {e:?}"))?;
    enigo
        .key(Key::Unicode('v'), Direction::Click)
        .map_err(|e| anyhow::anyhow!("enigo paste: {e:?}"))?;
    enigo
        .key(modifier, Direction::Release)
        .map_err(|e| anyhow::anyhow!("enigo modifier release: {e:?}"))?;

    // Restore the user's previous clipboard contents.
    if let Some(prev) = previous {
        sleep(Duration::from_millis(120));
        let _ = clipboard.set_text(prev);
    }
    Ok(())
}
