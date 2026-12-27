import { defineConfig } from "vite";
import { resolve } from "node:path";

// Two pages: index.html (the account rail and the full-window screens) and bar.html (the bar above an account).
// Port 8161 is MultiMuse's dev-server port in ~/Repos/LocalCaddy/ports.toml.
export default defineConfig({
  clearScreen: false,
  server: { host: "127.0.0.1", port: 8161, strictPort: true },
  build: {
    rollupOptions: { input: { index: resolve(__dirname, "index.html"), bar: resolve(__dirname, "bar.html") } },
  },
});
