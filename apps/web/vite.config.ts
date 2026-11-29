import { fileURLToPath, URL } from 'node:url'
import babel from '@rolldown/plugin-babel'
import tailwindcss from '@tailwindcss/vite'
import react, { reactCompilerPreset } from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

const api = process.env.VITE_API_PROXY ?? 'http://127.0.0.1:3002'

// The server embeds dist/ and serves it under /dashboard (apps/server/src/dashboard.rs).
// https://vite.dev/config/
export default defineConfig({
  base: '/dashboard/',
  resolve: {
    alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
  },
  plugins: [react(), tailwindcss(), babel({ presets: [reactCompilerPreset()] })],
  server: {
    // Ports 3002+ only on this machine; the API runs on 3002.
    port: 3003,
    strictPort: true,
    proxy: { '/api': api },
  },
})
