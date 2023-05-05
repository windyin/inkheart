import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import postcss from './postcss.config'

// https://vitejs.dev/config/
export default defineConfig({
  css: {
    postcss,
  },
  plugins: [svelte()],
  publicDir: 'static',
  build: {
    rollupOptions: {
      output: {
        assetFileNames: (assetInfo) => {
          let extType = assetInfo.name.split('.').at(1)
          if (/png|jpe?g|svg|gif|tiff|bmp|ico/i.test(extType)) {
            extType = 'img'
          }
          return `public/assets/${extType}/[name]-[hash][extname]`
        },
        chunkFileNames: 'public/assets/js/[name]-[hash].js',
        entryFileNames: 'public/assets/js/[name]-[hash].js',
      },
    },
  },
})
