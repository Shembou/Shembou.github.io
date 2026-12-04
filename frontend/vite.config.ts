import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// https://vite.dev/config/
export default defineConfig({
  // URL path the site is served from. GitHub Pages serves this repo from
  // https://shembou.github.io/portfolio/, so the deploy workflow sets
  // BASE_PATH=/portfolio/. Locally it defaults to `/`.
  base: process.env.BASE_PATH || '/',
  devtools: {
    // Remove this `apply` property to enable devtools for build as well
    apply: 'serve',
  },
  plugins: [svelte()],
})
