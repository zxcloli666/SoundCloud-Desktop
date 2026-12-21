import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;
let sliceVersion = 0;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function setAppIconSlice(store, overrides = {}) {
  store.apply({
    key: 'app_icon.state',
    version: ++sliceVersion,
    value: makeState(overrides),
  });
}

function makeState(overrides = {}) {
  return {
    choice: 'ember',
    version: 3,
    custom_allowed: true,
    persistence: 'persistent',
    presets: [
      { id: 'ember', name: 'Ember' },
      { id: 'wave', name: 'Wave' },
      { id: 'vinyl', name: 'Vinyl' },
    ],
    texts: {
      title: 'App icon',
      desc: 'The window, the tray, the taskbar and the Dock.',
      dock: 'When the app is closed, the Dock shows the standard icon.',
      sandbox: 'Flatpak manages the launcher icon, while the window and tray still update.',
      custom: 'My picture',
      pick: 'Choose a picture',
      reset: 'Default icon',
    },
    ...overrides,
  };
}

test('AppIconCard hides caveat tooltip when persistent and shows active badge', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { AppIconCard } = await vite.ssrLoadModule('/src/settings/appearance/AppIconCard.tsx');
  await ensureLocale('en');

  setAppIconSlice(store, { choice: 'wave' });
  const html = renderToStaticMarkup(createElement(AppIconCard));

  assert.doesNotMatch(html, /data-ui="settings-info"/);
  assert.match(html, /aria-checked="true"[^>]*title="Wave"/);
  assert.match(html, /class="ap-icon-tile__badge"/);
  assert.match(html, /Choose image/);
  assert.doesNotMatch(html, /Reset/);
});

test('AppIconCard shows platform info tooltip for runtime_only and sandbox_managed', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { AppIconCard } = await vite.ssrLoadModule('/src/settings/appearance/AppIconCard.tsx');
  await ensureLocale('en');

  setAppIconSlice(store, { persistence: 'runtime_only' });
  const runtimeHtml = renderToStaticMarkup(createElement(AppIconCard));
  assert.match(runtimeHtml, /data-ui="settings-info"/);
  assert.match(runtimeHtml, /Dock shows the standard icon/);

  setAppIconSlice(store, { persistence: 'sandbox_managed' });
  const sandboxHtml = renderToStaticMarkup(createElement(AppIconCard));
  assert.match(sandboxHtml, /data-ui="settings-info"/);
  assert.match(sandboxHtml, /Flatpak manages the launcher icon/);
});

test('AppIconCard renders custom tile with cache-busted url and reset button', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { AppIconCard } = await vite.ssrLoadModule('/src/settings/appearance/AppIconCard.tsx');
  await ensureLocale('en');

  setAppIconSlice(store, { choice: 'custom', version: 7 });
  const html = renderToStaticMarkup(createElement(AppIconCard));
  assert.match(html, /\/m\/app_icon\/current\?v=7/);
  assert.match(html, /Reset/);
});
