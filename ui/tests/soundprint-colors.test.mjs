import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;
let sliceVersion = 9500;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('soundprint bar plot follows the app accent palette instead of genre colors', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  store.apply({
    key: 'settings.core',
    version: ++sliceVersion,
    value: { language: 'en' },
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { SoundprintBars } = await vite.ssrLoadModule('/src/library/SoundprintBars.tsx');
  const html = renderToStaticMarkup(
    createElement(SoundprintBars, {
      spectrum: [
        { genre: 'Electronic', share: 0.55, color: '#22c55e' },
        { genre: 'House', share: 0.3, color: '#c026d3' },
        { genre: 'Ambient', share: 0.15, color: '#f59e0b' },
      ],
      selected: null,
    }),
  );

  assert.match(html, /data-ui="soundprint"/);
  assert.match(html, /lib-sp__ico/);
  assert.match(html, /lib-sp__fill/);
  assert.doesNotMatch(html, /#22c55e|#c026d3|#f59e0b/);
  assert.doesNotMatch(html, /linear-gradient/);

  const tsx = readFileSync(uiPath('src/library/SoundprintBars.tsx'), 'utf8');
  assert.doesNotMatch(tsx, /item\.color/);
  assert.doesNotMatch(tsx, /spectrum\[0\]\?\.color/);

  const css = readFileSync(uiPath('src/library/SoundPrintMasthead.css'), 'utf8');
  const ico = css.match(/\.lib-sp__ico\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(ico, /color:\s*var\(--color-accent\)/);
  const fill = css.match(/\.lib-sp__fill\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(fill, /var\(--color-accent\)/);
  assert.match(fill, /var\(--accent-rgb\)/);
});
