import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk'];
const KEYS = [
  'offDownloadedTitle',
  'offDownloadedEmpty',
  'downloadTrack',
  'removeDownload',
  'stDownloadTitle',
  'stAutoDownloadLikes',
  'stAutoDownloadLikesDesc',
];

let vite;
let sliceVersion = 0;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function apply(store, key, value) {
  store.apply({ key, version: ++sliceVersion, value });
}

test('all 10 locales define downloaded section strings without dashes', async () => {
  for (const lang of LOCALES) {
    const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
    const dict = mod.default;
    for (const key of KEYS) {
      assert.equal(typeof dict[key], 'string', `${lang} missing ${key}`);
      assert.ok(dict[key].length > 0, `${lang} empty ${key}`);
      assert.equal(/[—–]/.test(dict[key]), false, `${lang}.${key} contains em/en dash`);
    }
  }
});

test('downloaded tracks get a check mark in track rows', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');

  const { TrackRow } = await vite.ssrLoadModule('/src/ui/TrackRow.tsx');
  const props = {
    cover: null,
    title: 'Saved Track',
    subtitle: 'Artist',
    onPlay: () => {},
  };

  const plain = renderToStaticMarkup(
    createElement(TrackRow, { ...props, urn: 'soundcloud:tracks:1' }),
  );
  assert.doesNotMatch(plain, /data-ui="downloaded-mark"/);

  apply(store, 'cache.saved', { urns: ['soundcloud:tracks:1', 'soundcloud:tracks:2'] });
  const marked = renderToStaticMarkup(
    createElement(TrackRow, { ...props, urn: 'soundcloud:tracks:1' }),
  );
  assert.match(marked, /data-ui="downloaded-mark"/);
  assert.match(marked, /aria-label="Downloaded"/);

  const other = renderToStaticMarkup(
    createElement(TrackRow, { ...props, urn: 'soundcloud:tracks:3' }),
  );
  assert.doesNotMatch(other, /data-ui="downloaded-mark"/);
});

test('offline toolbar puts downloaded first and reports its count', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  apply(store, 'ui.offline_toolbar', {
    section: 'downloaded',
    sort: 'custom',
    filter: 'all',
    query: '',
    likes_count: 4,
    downloaded_count: 3,
    cached_count: 7,
    playlists_count: 1,
    local_count: 2,
    playable_count: 3,
  });
  const { OfflineToolbar } = await vite.ssrLoadModule('/src/offline/OfflineToolbar.tsx');
  const html = renderToStaticMarkup(createElement(OfflineToolbar));

  const tabs = [...html.matchAll(/data-ui="tab"[^>]*>([\s\S]*?)<\/button>/g)].map((m) =>
    m[1]
      .replace(/<[^>]+>/g, ' ')
      .replace(/\s+/g, ' ')
      .trim(),
  );
  assert.equal(tabs.length, 5);
  assert.equal(tabs[0], 'Downloaded 3');
  assert.match(html, /data-ui="tab" data-active="true"/);
});

test('mobile player download control reflects saved state', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  apply(store, 'ui.player_track', {
    urn: 'soundcloud:tracks:42',
    is_local: false,
    title: 'Mobile Track',
    artist: 'Mobile Artist',
    cover_raw: null,
    primary_artist_id: '1',
    user_urn: null,
    artist_route: null,
    album_route: null,
    album_title: null,
    quality: 'hq',
    duration_ms: 180000,
    rating: null,
    has_video: false,
  });
  apply(store, 'ui.player_reactions', {
    urn: 'soundcloud:tracks:42',
    usable: true,
    liked: false,
    superliked: false,
    disliked: false,
  });
  const { MobilePlayerBar } = await vite.ssrLoadModule('/src/player/MobilePlayerBar.tsx');
  const tagOf = (html) => html.match(/<button[^>]*data-ui="player-download"[^>]*>/)?.[0] ?? '';

  apply(store, 'cache.saved', { urns: [] });
  let html = renderToStaticMarkup(createElement(MobilePlayerBar));
  assert.match(tagOf(html), /aria-pressed="false"/);
  assert.match(tagOf(html), /aria-label="Download"/);

  apply(store, 'cache.saved', { urns: ['soundcloud:tracks:42'] });
  html = renderToStaticMarkup(createElement(MobilePlayerBar));
  assert.match(tagOf(html), /aria-pressed="true"/);
  assert.match(tagOf(html), /aria-label="Remove download"/);
});

test('audio settings expose auto download likes toggle', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  apply(store, 'settings.desktop', { auto_download_likes: true });
  const { AudioSection } = await vite.ssrLoadModule('/src/settings/audio/AudioSection.tsx');
  const html = renderToStaticMarkup(createElement(AudioSection));
  assert.match(html, />Downloads</);
  assert.match(html, />Download liked tracks</);
  assert.match(html, /Existing likes are not downloaded/);
  const toggle = html.match(/<button[^>]*aria-label="Download liked tracks"[^>]*>/)?.[0] ?? '';
  assert.match(toggle, /role="switch"/);
  assert.match(toggle, /aria-checked="true"/);
});
