import { defineConfig } from 'vite';

// https://vitejs.dev/config
export default defineConfig({
  define: {
    'process.env.GITHUB_OWNER': JSON.stringify(process.env.GITHUB_OWNER || 'block'),
    'process.env.GITHUB_REPO': JSON.stringify(process.env.GITHUB_REPO || 'cognix'),
    'process.env.COGNIX_BUNDLE_NAME': JSON.stringify(process.env.COGNIX_BUNDLE_NAME || 'Cognix'),
  },
});
