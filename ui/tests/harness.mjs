import { resolve } from 'node:path';
import { createServer } from 'vite';

const UI_ROOT = resolve(import.meta.dirname, '..');

export function uiPath(...parts) {
  return resolve(UI_ROOT, ...parts);
}

function installBrowserGlobals() {
  if (typeof globalThis.window !== 'undefined') return;
  const noop = () => {};
  const win = {
    location: { pathname: '/', search: '', hash: '', href: 'http://127.0.0.1/' },
    history: { state: null, pushState: noop, replaceState: noop, back: noop, forward: noop },
    addEventListener: noop,
    removeEventListener: noop,
    matchMedia: () => ({
      matches: false,
      addEventListener: noop,
      removeEventListener: noop,
    }),
    setTimeout: globalThis.setTimeout,
    clearTimeout: globalThis.clearTimeout,
  };
  globalThis.window = win;
  globalThis.document = {
    visibilityState: 'visible',
    addEventListener: noop,
    removeEventListener: noop,
    getElementById: () => null,
    documentElement: { dataset: {} },
  };
}

export async function createUiVite(extraPlugins = []) {
  installBrowserGlobals();
  return createServer({
    root: UI_ROOT,
    configFile: false,
    logLevel: 'error',
    server: { middlewareMode: true, hmr: false, ws: false },
    appType: 'custom',
    plugins: [
      {
        name: 'stub-css-and-assets',
        enforce: 'pre',
        load(id) {
          if (id.endsWith('.css')) return 'export default {};';
          return null;
        },
      },
      ...extraPlugins,
    ],
  });
}
