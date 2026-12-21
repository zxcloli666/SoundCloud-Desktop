import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;
let store;
let version = 1;

function setSlice(key, value) {
  version += 1;
  store.apply({ key, version, value });
}

before(async () => {
  vite = await createUiVite();
  store = await vite.ssrLoadModule('/src/core/store.ts');
});

after(async () => {
  await vite.close();
});

test('SoundForgeCard renders reactor pipeline, status pill, and bottom banner', async () => {
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  await i18n.ensureLocale('ru');
  setSlice('settings.core', { language: 'ru' });
  setSlice('ui.perf', {
    perf_mode: 'beauty',
    software: false,
    light: false,
    glow: true,
    blur_scale: 1,
    crate_max_layers: 5,
    auth_star_ratio: 1,
    tray_stock_opacity: 0.55,
  });
  setSlice('cache.forge', {
    ffmpeg: 'ready',
    incoming: 0,
    incoming_bytes: 0,
    transcoding: 0,
    transcoding_urns: [],
    clean: 151,
    clean_bytes: 501_000_000,
  });

  const { SoundForgeCard } = await vite.ssrLoadModule('/src/settings/advanced/SoundForgeCard.tsx');
  const html = renderToStaticMarkup(createElement(SoundForgeCard));

  assert.match(html, /Кузница/);
  assert.match(html, /Сырьё перековывается в чистый m4a/);
  assert.match(html, /class="set-chip forge-pill"/);
  assert.match(html, /class="forge-pill__dot"/);
  assert.match(html, /class="forge-rail"/);
  assert.match(html, /class="forge-core"/);
  assert.match(html, /class="forge-core__outer is-spin forge-anim"/);
  assert.match(html, /class="forge-core__inner is-spin forge-anim"/);
  assert.match(html, /class="forge-glyph is-accent has-glow"/);
  assert.match(html, /class="forge-meta"/);
  assert.match(html, /Движок/);
  assert.match(html, /151/);
  assert.match(html, /пусто/);
  assert.match(html, /class="forge-banner"/);
});

test('PageGlow stays active in calm mode by default and CoverTint mounts when enabled', async () => {
  setSlice('ui.scene_glow', {
    live: true,
    animate: true,
    drift: true,
    a: 'rgb(240 76 92)',
    b: 'rgb(244 121 133)',
    c: 'rgb(184 58 70)',
    cover_tint: false,
    cover_a: null,
    cover_b: null,
  });

  const { CoverTint, PageGlow } = await vite.ssrLoadModule('/src/shell/BackgroundLayers.tsx');
  const glowHtml = renderToStaticMarkup(createElement(PageGlow));
  const tintOffHtml = renderToStaticMarkup(createElement(CoverTint));

  assert.match(glowHtml, /data-ui="page-glow"/);
  assert.match(glowHtml, /data-level="calm"/);
  assert.match(glowHtml, /data-animate=""/);
  assert.match(glowHtml, /data-drift=""/);
  assert.match(glowHtml, /--glow-a:rgb\(240 76 92\)/);
  assert.equal(tintOffHtml, '');

  setSlice('ui.scene_glow', {
    live: false,
    animate: true,
    drift: true,
    a: 'rgb(240 76 92)',
    b: 'rgb(244 121 133)',
    c: 'rgb(184 58 70)',
    cover_tint: true,
    cover_a: 'rgb(120 80 220)',
    cover_b: 'rgb(220 90 140)',
  });
  const quietGlowHtml = renderToStaticMarkup(createElement(PageGlow));
  const tintOnHtml = renderToStaticMarkup(createElement(CoverTint));

  assert.match(quietGlowHtml, /data-level="off"/);
  assert.match(tintOnHtml, /class="sh-cover-tint"/);
  assert.match(tintOnHtml, /--cover-a:rgb\(120 80 220\)/);
});

test('BackgroundLayers.css and tokens.css define page/star levels, cover-tint, and ink-lift-mix', () => {
  const bgCss = readFileSync(uiPath('src/shell/BackgroundLayers.css'), 'utf8');
  assert.match(bgCss, /@property --glow-a/);
  assert.match(bgCss, /@property --cover-a/);
  assert.match(bgCss, /\[data-ui="page-glow"\]\[data-level="page"\]/);
  assert.match(bgCss, /\[data-ui="page-glow"\]\[data-level="star"\]/);
  assert.match(
    bgCss,
    /\[data-ui="app"\]\[data-wall\] \[data-ui="page-glow"\]:not\(\[data-level="off"\]\)/,
  );
  assert.match(bgCss, /\.sh-cover-tint\s*\{/);

  const tokensCss = readFileSync(uiPath('src/ui/tokens.css'), 'utf8');
  assert.match(tokensCss, /--ink-lift-mix:\s*0%/);
  assert.match(tokensCss, /--ink-lift-mix:\s*36%/);
  assert.match(tokensCss, /--shell-pane:/);
  assert.match(tokensCss, /--shell-pane-hi:/);
});
