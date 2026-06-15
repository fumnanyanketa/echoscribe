import { defineConfig } from "vitest/config";

// Separate from vite.config.ts (which is rooted at src/ for the multi-window
// build). Tests live at the project root under test/.
export default defineConfig({
  root: __dirname,
  test: {
    include: ["test/**/*.{test,spec}.ts"],
    environment: "node",
  },
});
