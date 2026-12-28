import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk'];
const MOBILE_KEYS = ['stMobileTitle', 'stMobileDesc', 'stMobileToggle', 'stMobileToggleDesc'];

let vite;
let sliceVersion = 10;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function apply(store, key, value) {
  store.apply({ key, version: ++sliceVersion, value });
}

test('all 10 locales define mobile interface strings without dashes', async () => {
  for (const lang of LOCALES) {
    const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
    const dict = mod.default;
    for (const key of MOBILE_KEYS) {
      assert.equal(typeof dict[key], 'string', `${lang} missing ${key}`);
      assert.ok(dict[key].length > 0, `${lang} empty ${key}`);
      assert.equal(/[—–]/.test(dict[key]), false, `${lang}.${key} contains em/en dash`);
    }
  }
});

test('mobile tab bar uses sidebar order for the primary tabs', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'ui.layouts', {
    sidebar: [
      { id: 'home', hidden: false },
      { id: 'moments', hidden: false },
      { id: 'search', hidden: false },
      { id: 'discover', hidden: false },
      { id: 'library', hidden: false },
      { id: 'chats', hidden: false },
    ],
  });
  const { MobileTabBar } = await vite.ssrLoadModule('/src/shell/MobileTabBar.tsx');
  const html = renderToStaticMarkup(createElement(MobileTabBar));

  assert.match(html, /data-ui="mobile-tabbar"/);
  assert.equal([...html.matchAll(/data-ui="mobile-tab"/g)].length, 5);
  const order = ['/home', '/moments', '/discover', '/library', '/chats'].map((href) =>
    html.indexOf(`href="${href}"`),
  );
  assert.ok(order.every((index) => index >= 0));
  assert.deepEqual(
    [...order].sort((a, b) => a - b),
    order,
  );
  assert.doesNotMatch(html, /href="\/search"/);
});

test('mobile mode persists its flag and switches the shell layout', async () => {
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'auth.session', {
    logged_in: true,
    user: { urn: 'soundcloud:users:1', username: 'Tester', avatar_url: null },
    premium: false,
  });
  apply(store, 'settings.core', { language: 'en' });
  const zones = { title: [], left: [], before: [], after: [], right: [] };
  const surface = { entries: [], zones, all_zones: zones, is_default: true };
  apply(store, 'ui.layouts', {
    sidebar: [
      { id: 'home', hidden: false },
      { id: 'chats', hidden: false },
    ],
    quick: [],
    library: [],
    home: [],
    stations: [],
    player: surface,
    deck: surface,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { AppShell } = await vite.ssrLoadModule('/src/shell/AppShell.tsx');

  mobile.setMobileUi(true);
  assert.equal(mobile.isMobileUi(), true);
  assert.equal(globalThis.document.documentElement.dataset.mobile, '');

  const mobileHtml = renderToStaticMarkup(createElement(AppShell));
  assert.match(mobileHtml, /data-ui="app"[^>]*data-mobile=""/);
  assert.match(mobileHtml, /data-ui="mobile-header"/);
  assert.match(mobileHtml, /data-ui="mobile-tabbar"/);
  assert.match(mobileHtml, /data-ui="mobile-player-bar"/);
  assert.match(mobileHtml, /data-ui="player"/);
  assert.doesNotMatch(mobileHtml, /data-ui="titlebar"/);
  assert.doesNotMatch(mobileHtml, /data-ui="sidebar"/);

  mobile.setMobileUi(false);
  assert.equal(mobile.isMobileUi(), false);
  assert.equal('mobile' in globalThis.document.documentElement.dataset, false);

  const desktopHtml = renderToStaticMarkup(createElement(AppShell));
  assert.match(desktopHtml, /data-ui="titlebar"/);
  assert.match(desktopHtml, /data-ui="sidebar"/);
  assert.doesNotMatch(desktopHtml, /data-ui="mobile-tabbar"/);
  assert.doesNotMatch(desktopHtml, /data-ui="mobile-header"/);
  assert.doesNotMatch(desktopHtml, /data-ui="mobile-player-bar"/);
});

function trackView(overrides = {}) {
  return {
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
    ...overrides,
  };
}

test('mobile player bar shows cover, track text, like and play controls', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.player_track', trackView());
  apply(store, 'ui.player_reactions', {
    urn: 'soundcloud:tracks:42',
    usable: true,
    liked: true,
    superliked: false,
    disliked: false,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MobilePlayerBar } = await vite.ssrLoadModule('/src/player/MobilePlayerBar.tsx');

  const html = renderToStaticMarkup(createElement(MobilePlayerBar));
  assert.match(html, /data-ui="mobile-player-bar"/);
  assert.match(html, /class="mpb-cover"/);
  assert.match(html, /data-ui="player-title"[^>]*>Mobile Track</);
  assert.match(html, /data-ui="player-artist"[^>]*>Mobile Artist</);
  assert.match(html, /data-ui="player-like"/);
  assert.match(html, /data-ui="play-button"/);
  assert.match(html, /data-ui="player-seek"/);
});

test('fullscreen mobile player renders track, seek, transport and actions', async () => {
  const portalVite = await createUiVite([
    {
      name: 'inline-portal',
      enforce: 'pre',
      transform(code, id) {
        if (id.endsWith('/player/MobileNowPlaying.tsx')) {
          return code.replace('createPortal(', '((node) => node)(');
        }
        return null;
      },
    },
  ]);
  try {
    const store = await portalVite.ssrLoadModule('/src/core/store.ts');
    store.apply({ key: 'settings.core', version: 1001, value: { language: 'en' } });
    store.apply({ key: 'ui.player_track', version: 1002, value: trackView() });
    store.apply({
      key: 'ui.player_reactions',
      version: 1003,
      value: {
        urn: 'soundcloud:tracks:42',
        usable: true,
        liked: false,
        superliked: false,
        disliked: false,
      },
    });
    const { ensureLocale } = await portalVite.ssrLoadModule('/src/i18n/index.ts');
    await ensureLocale('en');
    const { MobileNowPlaying } = await portalVite.ssrLoadModule('/src/player/MobileNowPlaying.tsx');

    const closed = renderToStaticMarkup(
      createElement(MobileNowPlaying, { open: false, onClose: () => {} }),
    );
    assert.equal(closed, '');

    const html = renderToStaticMarkup(
      createElement(MobileNowPlaying, { open: true, onClose: () => {} }),
    );
    assert.match(html, /data-ui="mobile-now-playing"/);
    assert.match(html, /class="mnp-art-frame"/);
    assert.match(html, /href="\/track\/soundcloud%3Atracks%3A42"/);
    assert.match(html, /data-ui="mnp-title"[^>]*>Mobile Track</);
    assert.match(html, /data-ui="mnp-artist"[^>]*>Mobile Artist</);
    assert.match(html, /data-ui="player-seek"/);
    assert.match(html, /data-ui="player-transport"/);
    assert.match(html, /data-ui="player-shuffle"/);
    assert.match(html, /data-ui="player-repeat"/);
    assert.match(html, /data-ui="player-like"/);
    assert.match(html, /data-ui="player-dislike"/);
    assert.match(html, /data-ui="player-playlist"/);
  } finally {
    await portalVite.close();
  }
});

test('mobile dock and player are floating rounded cards', () => {
  const tabCss = readFileSync(uiPath('src/shell/MobileTabBar.css'), 'utf8');
  const tabRule = tabCss.match(/\.m-tabbar\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(tabRule, /margin:\s*0\s*10px\s*10px\s*;/);
  assert.match(tabRule, /border-radius:\s*22px\s*;/);

  const shellCss = readFileSync(uiPath('src/shell/MobileShell.css'), 'utf8');
  const hostRule = shellCss.match(/html\[data-mobile\]\s+\.npb\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(hostRule, /margin:\s*0\s*10px\s*10px\s*;/);
  const dockRule = shellCss.match(/html\[data-mobile\]\s+\.npb-dock\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(dockRule, /border-radius:\s*20px\s*;/);
});
