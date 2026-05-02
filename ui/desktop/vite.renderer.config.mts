import { defineConfig } from 'vite';
import tailwindcss from '@tailwindcss/vite';

// https://vitejs.dev/config
export default defineConfig({
  define: {
    'process.env.COGNIX_TUNNEL': JSON.stringify(process.env.COGNIX_TUNNEL !== 'no' && process.env.COGNIX_TUNNEL !== 'none'),
  },

  plugins: [tailwindcss()],

  build: {
    target: 'esnext'
  },
});
