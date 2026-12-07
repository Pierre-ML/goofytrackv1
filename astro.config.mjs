import { defineConfig } from 'astro/config';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  output: 'static',
  server: { port: 4321 },
  vite: {
    plugins: [tailwindcss()],
    clearScreen: false,
    // Rust's build output (target/, locked by Windows while cargo writes it) and the Rust sources are not the
    // launcher's: watching them only gives EBUSY errors and pointless reloads
    server: { watch: { ignored: ['**/target/**', '**/src-tauri/**', '**/crates/**', '**/game/**', '**/assets/**'] } },
  },
});
