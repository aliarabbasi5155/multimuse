import { defineConfig } from "vite";

// Port 8161 is MultiMuse's dev-server port in ~/Repos/LocalCaddy/ports.toml.
export default defineConfig({
  clearScreen: false,
  server: { host: "127.0.0.1", port: 8161, strictPort: true },
});
