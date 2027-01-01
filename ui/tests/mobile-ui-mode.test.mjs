import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk'];
const MOBILE_KEYS = [
  'stMobileTitle',
  'stMobileDesc',
  'stMobileToggle',
  'stMobileToggleDesc',
  'navTabs',
];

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
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MobileTabBar } = await vite.ssrLoadModule('/src/shell/MobileTabBar.tsx');
  const html = renderToStaticMarkup(createElement(MobileTabBar));

  assert.match(html, /data-ui="mobile-tabbar"/);
  assert.match(html, /aria-label="Main navigation"/);
  assert.doesNotMatch(html, /aria-label="Home"/);
  assert.equal([...html.matchAll(/data-ui="mobile-tab"/g)].length, 5);
  const order = ['/home', '/moments', '/discover', '/chats', '/library'].map((href) =>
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
  assert.match(html, /data-ui="player-download"/);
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
          return code.replace(
            "import { createPortal } from 'react-dom';",
            'const createPortal = (node) => node;',
          );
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
    assert.match(html, /data-ui="player-download"/);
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
  const hiddenDockRule =
    shellCss.match(
      /html\[data-mobile\]\s+\.npb\[data-home-hidden="true"\]\s+\.npb-dock\s*\{([^}]*)\}/,
    )?.[1] ?? '';
  assert.match(hiddenDockRule, /pointer-events:\s*none\s*;/);
});

test('network check service rows fit the mobile modal width', () => {
  const modalCss = readFileSync(uiPath('src/ui/Modal.css'), 'utf8');
  const backdrop = modalCss.match(/\.ui-modal-backdrop\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(backdrop, /grid-template-columns:\s*minmax\(0,\s*1fr\)\s*;/);
  const wrap = modalCss.match(/\.ui-modal-wrap\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(wrap, /min-width:\s*0\s*;/);

  const netCss = readFileSync(uiPath('src/net-check/NetCheck.css'), 'utf8');
  const mobileNet = netCss.match(/@media \(max-width: 560px\)\s*\{([\s\S]*)\}/)?.[1] ?? '';
  assert.match(mobileNet, /\.nc-scroll\s*\{[^}]*padding:\s*22px 14px 4px/);

  const rowsCss = readFileSync(uiPath('src/net-check/NetCheckRows.css'), 'utf8');
  const table = rowsCss.match(/\.nc-table\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(table, /min-width:\s*0\s*;/);
  assert.match(table, /overflow:\s*hidden\s*;/);
  const mobileRows = rowsCss.match(/@media \(max-width: 560px\)\s*\{([\s\S]*)\}/)?.[1] ?? '';
  assert.match(mobileRows, /\.nc-row\s*\{[^}]*padding:\s*9px 10px/);
  assert.match(mobileRows, /\.nc-table__col,\s*\.nc-cell\s*\{[^}]*width:\s*24px/);
});

test('recap hides the player and the search field in mobile and desktop shells', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { navigate } = await vite.ssrLoadModule('/src/router/index.ts');
  apply(store, 'auth.session', {
    logged_in: true,
    user: { urn: 'soundcloud:users:1', username: 'Tester', avatar_url: null },
    premium: false,
  });
  apply(store, 'settings.core', { language: 'en' });
  const zones = { title: [], left: [], before: [], after: [], right: [] };
  const surface = { entries: [], zones, all_zones: zones, is_default: true };
  apply(store, 'ui.layouts', {
    sidebar: [{ id: 'home', hidden: false }],
    quick: [],
    library: [],
    home: [],
    stations: [],
    player: surface,
    deck: surface,
  });
  apply(store, 'ui.player_track', {
    ...trackView(),
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { AppShell } = await vite.ssrLoadModule('/src/shell/AppShell.tsx');
  navigate('/recap');
  try {
    mobile.setMobileUi(true);
    const mobileHtml = renderToStaticMarkup(createElement(AppShell));
    assert.doesNotMatch(mobileHtml, /data-ui="player"/);
    assert.doesNotMatch(mobileHtml, /data-ui="mobile-player-bar"/);
    assert.doesNotMatch(mobileHtml, /data-ui="search"/);
    mobile.setMobileUi(false);

    const desktopHtml = renderToStaticMarkup(createElement(AppShell));
    assert.doesNotMatch(desktopHtml, /data-ui="player"/);
    assert.doesNotMatch(desktopHtml, /data-ui="search"/);
    assert.match(desktopHtml, /data-ui="titlebar"/);
  } finally {
    mobile.setMobileUi(false);
    navigate('/home', true);
  }
});

test('mobile settings uses a menu list and opens sections on a separate screen', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { SettingsPage } = await vite.ssrLoadModule('/src/settings/SettingsPage.tsx');

  mobile.setMobileUi(true);
  try {
    const list = renderToStaticMarkup(createElement(SettingsPage));
    assert.match(list, /data-ui="settings-mobile" data-view="list"/);
    assert.match(list, /data-ui="settings-mobile-menu"/);
    assert.match(list, /data-settings-id="general"/);
    assert.match(list, /data-settings-id="advanced"/);
    assert.doesNotMatch(list, /class="set-layout"/);
    assert.doesNotMatch(list, /data-ui="settings-nav"/);
  } finally {
    mobile.setMobileUi(false);
  }

  const { openSettings } = await vite.ssrLoadModule('/src/settings/openSettings.ts');
  openSettings('general');
  mobile.setMobileUi(true);
  try {
    const detail = renderToStaticMarkup(createElement(SettingsPage));
    assert.match(detail, /data-ui="settings-mobile" data-view="detail"/);
    assert.match(detail, /data-ui="settings-mobile-back"/);
    assert.match(detail, /aria-label="Back"/);
    assert.doesNotMatch(detail, /data-ui="settings-tabs"/);
    assert.doesNotMatch(detail, /data-ui="settings-mobile-menu"/);
  } finally {
    mobile.setMobileUi(false);
  }

  const settingsCss = readFileSync(uiPath('src/settings/settings.css'), 'utf8');
  const barRule = settingsCss.match(/\.set-mobile-bar\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(barRule, /margin:\s*0\s*-12px\s*;/);
  assert.match(settingsCss, /\.set-mobile\[data-view="detail"\][\s\S]*?padding-top:\s*0\s*;/);
});

test('mobile library shows profile card, toolbar without Soundprint and loading list', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.library_layout', {
    authenticated: true,
    validated: true,
    online: true,
    premium: false,
    username: 'Tester',
    avatar_raw: null,
    blocks: [],
    quick_pinned: [],
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { LibraryPage } = await vite.ssrLoadModule('/src/library/LibraryPage.tsx');

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(LibraryPage));
    assert.match(html, /data-ui="page" data-page="library"/);
    assert.match(html, /class="lib-masthead"/);
    assert.doesNotMatch(html, /data-ui="soundprint"/);
    assert.match(html, /data-ui="mobile-library-toolbar"/);
    const labels = [...html.matchAll(/ui-segmented__btn[^"]*"[^>]*>([^<]+)</g)].map((m) => m[1]);
    assert.deepEqual(labels, ['Likes', 'Playlists', 'History', 'Offline']);
    assert.match(html, /data-ui="mobile-library-loading"/);
    const libCss = readFileSync(uiPath('src/library/MobileLibraryPage.css'), 'utf8');
    const segRule = libCss.match(/\.mlib-seg\.ui-segmented\s*\{([^}]*)\}/)?.[1] ?? '';
    assert.match(segRule, /background:\s*var\(--shell-side-solid\)\s*;/);
    assert.doesNotMatch(segRule, /backdrop-filter/);
  } finally {
    mobile.setMobileUi(false);
  }

  const desktopHtml = renderToStaticMarkup(createElement(LibraryPage));
  assert.match(desktopHtml, /data-ui="page" data-page="library"/);
  assert.doesNotMatch(desktopHtml, /data-ui="mobile-library-toolbar"/);
});

test('mobile sound console opens as a bottom sheet like queue', async () => {
  const portalVite = await createUiVite([
    {
      name: 'inline-portal',
      enforce: 'pre',
      transform(code, id) {
        if (id.endsWith('/sound/SoundConsole.tsx') || id.endsWith('/ui/MobileSheet.tsx')) {
          return code.replace(
            "import { createPortal } from 'react-dom';",
            'const createPortal = (node) => node;',
          );
        }
        return null;
      },
    },
  ]);
  try {
    const store = await portalVite.ssrLoadModule('/src/core/store.ts');
    const mobile = await portalVite.ssrLoadModule('/src/core/mobile.ts');
    store.apply({ key: 'settings.core', version: 9001, value: { language: 'en' } });
    store.apply({
      key: 'ui.shell',
      version: 9002,
      value: { sound_open: true, sound_section: 'main' },
    });
    const { ensureLocale } = await portalVite.ssrLoadModule('/src/i18n/index.ts');
    await ensureLocale('en');
    const { SoundConsole } = await portalVite.ssrLoadModule('/src/sound/SoundConsole.tsx');

    mobile.setMobileUi(true);
    try {
      const html = renderToStaticMarkup(createElement(SoundConsole));
      assert.match(html, /class="msheet"/);
      assert.match(html, /data-ui="sound-console"/);
      assert.match(html, /sound-sheet-panel/);
      assert.match(html, /class="sound-sheet-scroll"/);
      assert.match(html, /class="msheet__grab"/);
      assert.doesNotMatch(html, /class="sound-overlay"/);
    } finally {
      mobile.setMobileUi(false);
    }

    const desktop = renderToStaticMarkup(createElement(SoundConsole));
    assert.match(desktop, /class="sound-overlay"/);
    assert.doesNotMatch(desktop, /sound-sheet-panel/);
  } finally {
    await portalVite.close();
  }

  const deckCss = readFileSync(uiPath('src/home/DeckControls.css'), 'utf8');
  const tray = deckCss.match(/\.dk-controls__tray\s*\{([^}]*)\}/)?.[1] ?? '';
  const group = deckCss.match(/\.dk-controls__group\s*\{([^}]*)\}/)?.[1] ?? '';
  assert.match(tray, /gap:\s*12px 10px\s*;/);
  assert.match(group, /gap:\s*10px\s*;/);
});

test('mobile home receives library blocks missing from Home and Soundprint', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');

  apply(store, 'ui.home_layout', { authenticated: true, blocks: ['river'] });
  apply(store, 'ui.library_layout', {
    authenticated: true,
    validated: true,
    online: true,
    premium: false,
    username: 'Tester',
    avatar_raw: null,
    blocks: [
      'fresh',
      'continue',
      'stats',
      'playlists',
      'liked_playlists',
      'liked_albums',
      'local',
      'artists',
      'superlikes',
      'likes',
      'dislikes',
    ],
    quick_pinned: [],
  });
  apply(store, 'ui.library_hub', {
    genre: null,
    soundprint: {
      has_data: true,
      spectrum: [{ genre: 'Pop', share: 0.6, color: '#ff5500' }],
      tint: null,
    },
    fresh: {
      items: [],
      tracks: [],
      total: 0,
      unheard: 0,
      loading: false,
      fetching: false,
      has_followings: false,
    },
    continue_tracks: [],
    stats_teaser: null,
    recap_year: null,
    playlists: [
      {
        urn: 'soundcloud:playlists:1',
        title: 'My Mix',
        owner: 'Tester',
        cover_raw: null,
        track_count: 3,
        likes_count: null,
        sharing: null,
        release_kind: null,
        genre: null,
      },
    ],
    playlists_count: 1,
    liked_playlists: [],
    liked_albums: [],
    local_tracks: [],
    local_count: 0,
    artists: [],
    artists_count: null,
    superlikes: [],
    superlikes_count: 0,
    likes: [
      {
        key: 't1',
        urn: 'soundcloud:tracks:1',
        title: 'Track One',
        artist: 'Artist',
        artist_urn: null,
        artist_route: null,
        album_id: null,
        cover_raw: null,
        duration_ms: 180000,
        plays: null,
        likes: null,
        age: null,
        genre: null,
        rating: null,
        has_video: false,
        superliked: false,
        heard: false,
      },
    ],
    likes_count: 1,
    disliked_count: 2,
    library_empty: false,
    notice: null,
    waiting_rails: [],
  });

  const { MobileHomeLibrary } = await vite.ssrLoadModule('/src/home/MobileHomeLibrary.tsx');
  const html = renderToStaticMarkup(createElement(MobileHomeLibrary));

  assert.match(html, /data-ui="mobile-home-library"/);
  assert.match(html, /data-ui="soundprint"/);
  assert.match(html, />Pop</);
  assert.match(html, /href="\/library\/playlists"/);
  assert.match(html, /href="\/library\/dislikes"/);
  assert.doesNotMatch(html, /href="\/library\/likes"/);
  assert.doesNotMatch(html, /href="\/library\/superlikes"/);
  assert.doesNotMatch(html, /href="\/library\/following"/);
});
