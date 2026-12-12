import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('SuperlikesHero renders SuperHeart at 56px directly on the tinted hero banner', async () => {
  const { SuperlikesHero } = await vite.ssrLoadModule('/src/library/SuperlikesTab.tsx');
  const html = renderToStaticMarkup(
    createElement(SuperlikesHero, {
      quota: { used: 3, limit: 10 },
      canPlay: true,
    }),
  );

  assert.match(html, /class="lib-super-hero"/);
  assert.match(html, /class="lib-super-hero__heart"/);
  assert.match(html, /<svg[^>]*width="56"[^>]*height="56"/);
  assert.match(html, /stop-color="var\(--color-superlike-from\)"/);
});

test('SuperlikesTab.css does not paint a matching gradient box behind SuperHeart', () => {
  const css = readFileSync(uiPath('src/library/SuperlikesTab.css'), 'utf8');
  const heartBlock = css.match(/\.lib-super-hero__heart\s*\{([^}]*)\}/);
  assert.ok(heartBlock, 'expected .lib-super-hero__heart rule');
  assert.doesNotMatch(heartBlock[1], /background\s*:/);
  assert.doesNotMatch(heartBlock[1], /--color-superlike-/);

  const heroBlock = css.match(/\.lib-super-hero\s*\{([^}]*)\}/);
  assert.ok(heroBlock, 'expected .lib-super-hero rule');
  assert.match(heroBlock[1], /color-mix\(in srgb, var\(--color-superlike-from\)/);
});
