import { defineConfig } from "vite";
import { resolve } from "node:path";

// One page: index.html, the shell (account rail, pane bars, dividers, full-window screens).
// Fixed dev-server port; fail instead of moving to another one.
export default defineConfig({
  clearScreen: false,
  server: { host: "127.0.0.1", port: 8161, strictPort: true },
  build: {
    rollupOptions: { input: { index: resolve(__dirname, "index.html") } },
  },
});
