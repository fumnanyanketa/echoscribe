import { defineConfig } from "vite";
import { resolve } from "node:path";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// EchoScribe V2 is a multi-window Tauri app. Each window loads its own HTML
// entry, so Vite is configured as a multi-page build (overlay + settings).
// https://vite.dev/config/
export default defineConfig(async () => ({
  // The frontend sources live under src/, with one HTML file per window.
  root: "src",
  publicDir: resolve(__dirname, "public"),

  build: {
    outDir: resolve(__dirname, "dist"),
    emptyOutDir: true,
    rollupOptions: {
      input: {
        overlay: resolve(__dirname, "src/overlay/overlay.html"),
        settings: resolve(__dirname, "src/settings/settings.html"),
      },
    },
  },

  // Prevent Vite from obscuring Rust errors during `tauri dev`.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: {
      // Tauri watches src-tauri itself; don't double-watch.
      ignored: ["**/src-tauri/**"],
    },
  },
}));
