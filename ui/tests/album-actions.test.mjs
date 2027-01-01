import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { act, createElement } from 'react';
import { createUiVite, uiPath } from './harness.mjs';
import { findElement, installMiniDom } from './mini-dom.mjs';

const doc = installMiniDom();

let vite;
let sliceVersion = 9000;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function apply(store, key, value) {
  store.apply({ key, version: ++sliceVersion, value });
}

test('album cast and playlist info blocks have no card framing', () => {
  for (const file of [
    'src/album/AlbumCastSection.css',
    'src/playlist/PlaylistSetRibbon.css',
    'src/playlist/PlaylistCurator.css',
  ]) {
    const css = readFileSync(uiPath(file), 'utf8');
    const block = css.match(/^(\.[a-z-]+)\s*\{([^}]*)\}/)?.[2] ?? '';
    assert.match(block, /border:\s*0\s*;/, `${file} has no border`);
    assert.match(block, /background:\s*transparent\s*;/, `${file} has no card background`);
  }
});

test('album actions are round icon-only buttons with a direct album download', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  apply(store, 'ui.album_hero', {
    id: '1',
    loaded: true,
    loading: false,
    fetching: false,
    error: null,
    offline_copy: false,
    title: 'Album Title',
    kind: 'album',
    cover_raw: null,
    verified: false,
    release_year: 2024,
    track_count: 5,
    available_count: 5,
    total_duration_ms: 900000,
    primary_artist: { id: '10', name: 'Artist', role: 'primary', avatar_raw: null },
    featured_artists: [{ id: '11', name: 'Featured', role: 'featured', avatar_raw: null }],
    has_star: false,
    aura: null,
    sc_playlist_urn: null,
  });
  apply(store, 'ui.album_play', {
    playing_from: false,
    paused_from: false,
    active_index: null,
    total: 5,
  });
  apply(store, 'ui.album_like', { urn: null, liked: false, count: null });
  apply(store, 'ui.album_save', {
    scope: 'album:1',
    title: 'Album Title',
    total: 5,
    saved: 0,
    estimated_bytes: 0,
    large_collection: false,
    caching: false,
    cache_preparing: false,
    cache_busy: false,
    cache_done: 0,
    cache_total: 0,
    cache_failed: 0,
    cache_skipped: 0,
    export_active: false,
    export_busy: false,
    export_cancelling: false,
    export_preparing: false,
    export_done: 0,
    export_total: 0,
    export_failed: 0,
    export_skipped: 0,
    export_format: 'm4a',
    mp3_supported: false,
  });

  const { AlbumHeroSection } = await vite.ssrLoadModule('/src/album/AlbumHeroSection.tsx');
  const calls = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    calls.push({ url: String(url), body: init?.body ? JSON.parse(init.body) : null });
    return { ok: true, json: async () => 0 };
  };
  const container = doc.createElement('div');
  doc.body.appendChild(container);
  const { createRoot } = await import('react-dom/client');
  const root = createRoot(container);
  try {
    await act(async () => {
      root.render(createElement(AlbumHeroSection));
    });
    const button = (ui) =>
      findElement(container, (element) => element.getAttribute('data-ui') === ui);
    for (const ui of ['album-play', 'album-shuffle', 'album-like', 'album-download']) {
      const el = button(ui);
      assert.ok(el, `${ui} button exists`);
      assert.equal(el.textContent, '', `${ui} has no text label`);
      assert.ok(el.getAttribute('aria-label'), `${ui} has an accessible label`);
    }

    await act(async () => {
      button('album-download').dispatchEvent(
        new (await import('./mini-dom.mjs')).MiniEvent('click', { bubbles: true }),
      );
    });
    assert.deepEqual(calls, [{ url: '/rpc/ui.album_save_cache', body: null }]);
  } finally {
    globalThis.fetch = previousFetch;
    await act(async () => {
      root.unmount();
    });
    container.remove();
  }

  const tsx = readFileSync(uiPath('src/album/AlbumHeroSection.tsx'), 'utf8');
  assert.doesNotMatch(tsx, /SaveCollectionMenu/);
  assert.doesNotMatch(tsx, /album_export/);

  const css = readFileSync(uiPath('src/album/AlbumHeroSection.css'), 'utf8');
  const artists = css.match(/\.alb-artists\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(artists, /justify-content:\s*center\s*;/);
  const actions = css.match(/\.alb-actions\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(actions, /flex-wrap:\s*nowrap\s*;/);
  const play = css.match(/\.alb-play-btn\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(play, /width:\s*52px\s*;/);
  assert.match(play, /height:\s*52px\s*;/);
  assert.match(play, /border-radius:\s*999px\s*;/);
  const pill = css.match(/\.alb-pill-btn\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(pill, /width:\s*40px\s*;/);
  assert.match(pill, /height:\s*40px\s*;/);
  assert.match(pill, /border-radius:\s*999px\s*;/);
});
