import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function makeAlbum(id, title, release_date, release_year) {
  return {
    id,
    title,
    kind: 'album',
    release_year,
    release_date,
    cover_raw: null,
    artist_id: `ar-${id}`,
    artist_name: `Artist ${id}`,
    track_count: 8,
    total_duration_ms: 1_800_000,
    star: false,
    reason: 'taste',
  };
}

test('DiscoverCatalog renders personalized album shelves and recent vs older release dates', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { DiscoverCatalog } = await vite.ssrLoadModule('/src/discover/DiscoverCatalog.tsx');

  store.apply({ key: 'settings.core', version: 1, value: { language: 'ru' } });
  await i18n.ensureLocale('ru');
  store.apply({
    key: 'ui.discover_catalog',
    version: 1,
    value: {
      tab: 'albums',
      query: '',
      album_mode: 'feed',
      album_kind: 'all',
      album_sort: 'recent',
      artist_sort: 'taste',
      artist_tag: 'all',
      tags: [],
      loading: false,
      fetching_more: false,
      error: false,
      has_more: false,
      capped: false,
      use_year_buckets: false,
      feed: {
        personalized: true,
        today: {
          window_days: 2,
          items: [makeAlbum('a1', 'Fresh Drop', '2026-12-13', 2026)],
        },
        week: {
          window_days: 7,
          items: [makeAlbum('a2', 'Week Drop', '2026-12-09', 2026)],
        },
        for_you: {
          window_days: null,
          items: [makeAlbum('a3', 'Archive Classic', '2023-05-10', 2023)],
        },
      },
      year_buckets: [],
      albums: [],
      artists: [],
    },
  });

  const html = renderToStaticMarkup(createElement(DiscoverCatalog));

  assert.match(html, /Альбомы сегодня/);
  assert.match(html, /На этой неделе/);
  assert.match(html, /По твоему вкусу/);
  assert.match(html, /Открыть весь каталог/);
  assert.match(html, /Fresh Drop/);
  assert.match(html, /Archive Classic/);
  assert.match(html, /2023/);
  assert.doesNotMatch(html, /ds-cat-years/);
});

test('DiscoverCatalog shows full catalog year buckets in catalog mode and taste sort on artists tab', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { DiscoverCatalog } = await vite.ssrLoadModule('/src/discover/DiscoverCatalog.tsx');

  store.apply({ key: 'settings.core', version: 2, value: { language: 'ru' } });
  await i18n.ensureLocale('ru');
  store.apply({
    key: 'ui.discover_catalog',
    version: 2,
    value: {
      tab: 'albums',
      query: '',
      album_mode: 'catalog',
      album_kind: 'all',
      album_sort: 'recent',
      artist_sort: 'taste',
      artist_tag: 'all',
      tags: [],
      loading: false,
      fetching_more: false,
      error: false,
      has_more: false,
      capped: false,
      use_year_buckets: true,
      feed: {
        personalized: false,
        today: { window_days: 1, items: [] },
        week: { window_days: 7, items: [] },
        for_you: { window_days: null, items: [] },
      },
      year_buckets: [{ year: 2026, items: [makeAlbum('b1', 'Year Album', '2026-12-10', 2026)] }],
      albums: [],
      artists: [],
    },
  });

  const catalogHtml = renderToStaticMarkup(createElement(DiscoverCatalog));
  assert.match(catalogHtml, /ds-cat-years/);
  assert.doesNotMatch(catalogHtml, /ds-feed-shelves/);

  store.apply({
    key: 'ui.discover_catalog',
    version: 3,
    value: {
      tab: 'artists',
      query: '',
      album_mode: 'feed',
      album_kind: 'all',
      album_sort: 'recent',
      artist_sort: 'taste',
      artist_tag: 'all',
      tags: [],
      loading: false,
      fetching_more: false,
      error: false,
      has_more: false,
      capped: false,
      use_year_buckets: false,
      feed: {
        personalized: false,
        today: { window_days: 1, items: [] },
        week: { window_days: 7, items: [] },
        for_you: { window_days: null, items: [] },
      },
      year_buckets: [],
      albums: [],
      artists: [
        {
          id: 'ar-1',
          name: 'Vespera',
          avatar_raw: null,
          verified: true,
          confidence: 1,
          country: 'JP',
          monthly_listeners: 120000,
          tracks_primary: 18,
          tracks_featured: 2,
          albums_count: 3,
          trend_pct: 12,
          tags: ['ambient'],
          star: true,
          aura_orbs: null,
        },
      ],
    },
  });

  const artistsHtml = renderToStaticMarkup(createElement(DiscoverCatalog));
  assert.match(
    artistsHtml,
    /data-active="true" class="ds-filter-chip is-active"><span>Для тебя<\/span>/,
  );
  assert.match(artistsHtml, /Vespera/);
});

test('AlbumGridCard reflects active and playing state from album queue context', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { AlbumGridCard } = await vite.ssrLoadModule('/src/discover/DiscoverCards.tsx');

  store.apply({ key: 'settings.core', version: 2, value: { language: 'ru' } });
  await i18n.ensureLocale('ru');

  const album = makeAlbum('al-77', 'Orbit', '2026-12-10', 2026);

  store.apply({
    key: 'player.queue',
    version: 1,
    value: { tracks: [], context: null },
  });
  store.apply({
    key: 'player.now',
    version: 1,
    value: { track: null, playing: false },
  });
  const idleHtml = renderToStaticMarkup(createElement(AlbumGridCard, { album }));
  assert.doesNotMatch(idleHtml, /is-playing/);
  assert.doesNotMatch(idleHtml, /data-active="true"/);
  assert.match(idleHtml, /class="ds-al-card__play" aria-pressed="false"/);

  store.apply({
    key: 'player.queue',
    version: 2,
    value: { tracks: ['t1'], context: { kind: 'album', id: 'al-77' } },
  });
  store.apply({
    key: 'player.now',
    version: 2,
    value: { track: 't1', playing: true },
  });
  const playingHtml = renderToStaticMarkup(createElement(AlbumGridCard, { album }));
  assert.match(
    playingHtml,
    /data-ui="playlist-card" data-active="true"[^>]*class="ds-al-card is-active is-playing"/,
  );
  assert.match(playingHtml, /class="ds-al-card__play is-playing" aria-pressed="true"/);

  store.apply({
    key: 'player.now',
    version: 3,
    value: { track: 't1', playing: false },
  });
  const pausedHtml = renderToStaticMarkup(createElement(AlbumGridCard, { album }));
  assert.match(
    pausedHtml,
    /data-ui="playlist-card" data-active="true"[^>]*class="ds-al-card is-active"/,
  );
  assert.doesNotMatch(pausedHtml, /is-playing/);
  assert.match(pausedHtml, /class="ds-al-card__play" aria-pressed="false"/);
});
