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

test('Moments CSS uses container queries and cqi with zero vw units', () => {
  const cardCss = readFileSync(uiPath('src/moments/MomentCard.css'), 'utf8');
  const pageCss = readFileSync(uiPath('src/moments/Moments.css'), 'utf8');
  const stageCss = readFileSync(uiPath('src/moments/MomentsStage.css'), 'utf8');

  assert.doesNotMatch(cardCss, /\dvw\b/);
  assert.doesNotMatch(pageCss, /\dvw\b/);
  assert.doesNotMatch(stageCss, /\dvw\b/);

  assert.match(pageCss, /\.mo-page\s*\{[^}]*container-type:\s*inline-size;/s);
  assert.match(stageCss, /\.mo-stage\s*\{[^}]*container-type:\s*inline-size;/s);
  assert.match(pageCss, /\.mo-top__filters\s*\{[^}]*flex-wrap:\s*wrap;/s);
  assert.match(stageCss, /\.mo-wave__times\s*\{[^}]*white-space:\s*nowrap;/s);

  assert.match(cardCss, /cqi/);
  assert.match(cardCss, /@container\s*\(max-width:\s*920px\)/);
  assert.match(cardCss, /@container\s*\(max-width:\s*680px\)/);
  assert.match(
    cardCss,
    /@container\s*\(max-width:\s*680px\)[\s\S]*\.mo-card__layout\s*\{[^}]*flex-direction:\s*column;/,
  );
  assert.match(cardCss, /\.mo-info\s*\{[^}]*min-width:\s*0;[^}]*flex:\s*1;/s);
});

test('MomentCard renders responsive layout structure and fallback cover', async () => {
  const { MomentCard } = await vite.ssrLoadModule('/src/moments/MomentCard.tsx');

  const html = renderToStaticMarkup(
    createElement(MomentCard, {
      card: {
        urn: 'soundcloud:tracks:200',
        title: 'Long Track Title',
        artist: 'Artist Name',
        artist_urn: 'soundcloud:users:1',
        artist_route: null,
        cover_raw: null,
        duration_ms: 180000,
        start_ms: 30000,
        length_ms: 30000,
        waveform_bars: [0.3, 0.7, 0.5],
        has_video: false,
        loading: false,
        failed: false,
        handed: false,
      },
      onToggle: () => {},
    }),
  );

  assert.match(html, /class="mo-card"/);
  assert.match(html, /class="mo-card__layout"/);
  assert.match(html, /class="mo-cover"/);
  assert.match(html, /class="mo-cover__fb"/);
  assert.match(html, /class="mo-info"/);
  assert.match(html, /class="mo-copy"/);
  assert.match(html, /data-ui="moment-wave"/);
  assert.match(html, /data-ui="moment-listen-full"/);
});

test('MomentsPage loading state uses fluid skeleton class instead of fixed 400px cover', async () => {
  const { MomentsPage } = await vite.ssrLoadModule('/src/moments/MomentsPage.tsx');
  const html = renderToStaticMarkup(createElement(MomentsPage));

  assert.match(html, /class="mo-loading"/);
  assert.match(html, /mo-loading__art/);
  assert.doesNotMatch(html, /width:400px;height:400px/);
});
