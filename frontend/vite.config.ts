import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// https://vite.dev/config/
export default defineConfig({
  // URL path the site is served from, set by the deploy workflow. The repo is
  // Shembou.github.io, so it's served from the root (`/`). A project repo
  // (e.g. github.com/Shembou/foo) would need BASE_PATH=/foo/ instead.
  base: process.env.BASE_PATH || '/',
  devtools: {
    // Remove this `apply` property to enable devtools for build as well
    apply: 'serve',
  },
  plugins: [svelte()],
})
