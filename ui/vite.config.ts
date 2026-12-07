import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    manifest: true,
    rolldownOptions: {
      input: {
        main: 'index.html',
        tray: 'tray.html',
        trayMenu: 'tray-menu.html',
      },
      output: {
        codeSplitting: {
          groups: [
            {
              name: 'vendor-core',
              minShareCount: 2,
              test: /\/(node_modules|src\/(core|i18n|router|ui\/|ErrorBoundary))/,
              priority: 20,
            },
            {
              name: 'app-shell',
              test: /\/src\/App\.tsx$/,
              includeDependenciesRecursively: true,
              priority: 10,
            },
          ],
        },
      },
    },
  },
});
