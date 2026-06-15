/*
 * Small DOM-free-ish UI helpers ported from V1 index.html so they can be
 * reused across windows and unit-tested in isolation.
 */

/** Count words the way V1 did: trimmed, split on whitespace runs. */
export function countWords(text: string): number {
  const trimmed = text.trim();
  return trimmed ? trimmed.split(/\s+/).length : 0;
}

/** Format the word-count label, e.g. "1 word" / "42 words" (V1 behavior). */
export function formatWordCount(text: string): string {
  const n = countWords(text);
  return `${n} word${n !== 1 ? "s" : ""}`;
}

/**
 * Join freshly transcribed text onto existing text with V1's spacing rule:
 * insert a single space unless the buffer is empty or already ends in
 * whitespace/newline.
 */
export function appendTranscript(existing: string, incoming: string): string {
  const needsSpace =
    existing.length > 0 && !existing.endsWith(" ") && !existing.endsWith("\n");
  return existing + (needsSpace ? " " : "") + incoming;
}

type ToastType = "" | "success" | "error";
let toastTimer: ReturnType<typeof setTimeout> | null = null;

/** Show a transient toast in the given element (ported from V1 showToast). */
export function showToast(
  el: HTMLElement,
  message: string,
  type: ToastType = ""
): void {
  if (toastTimer) clearTimeout(toastTimer);
  el.textContent = message;
  el.className = `toast ${type} show`;
  toastTimer = setTimeout(() => {
    el.className = `toast ${type}`;
  }, 3000);
}
