import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;
let version = 4000;

before(async () => {
  vite = await createUiVite();
  globalThis.window.innerHeight = 900;
  globalThis.window.innerWidth = 420;
  globalThis.document.createElement = () => ({ canPlayType: () => '' });
});

after(async () => {
  await vite.close();
});

function apply(store, key, value) {
  store.apply({ key, version: ++version, value });
}

test('mobile library masthead shows account name, star customization, sync and actions', async () => {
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
  const { MobileLibraryPage } = await vite.ssrLoadModule('/src/library/MobileLibraryPage.tsx');
  const { MobileHeader } = await vite.ssrLoadModule('/src/shell/MobileHeader.tsx');

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(MobileLibraryPage));
    assert.match(html, /class="lib-mm__top"/);
    assert.match(html, /class="lib-mm__name"[^>]*>.*Tester/);
    assert.doesNotMatch(html, /lib-mm__title\b|lib-mm__greet/);
    assert.match(html, /data-ui="library-style"/);
    assert.match(html, /data-ui="library-settings"/);
    assert.match(html, /lib-masthead__cta/);
    const ctaIdx = html.indexOf('lib-masthead__cta');
    const settingsIdx = html.indexOf('data-ui="library-settings"');
    assert.ok(ctaIdx > 0 && settingsIdx > ctaIdx, 'settings button sits right of Play your sound');
    const greetingIdx = html.indexOf('data-ui="greeting"');
    const styleIdx = html.indexOf('data-ui="library-style"');
    assert.ok(
      greetingIdx > 0 && styleIdx > greetingIdx,
      'star customization sits right of the account',
    );
  } finally {
    mobile.setMobileUi(false);
  }

  const header = renderToStaticMarkup(createElement(MobileHeader));
  assert.match(header, /data-ui="mobile-header"/);
  assert.doesNotMatch(header, /mobile-settings/);
});

test('lyrics header hides the panel collapse button in mobile mode', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { LyricsHeader } = await vite.ssrLoadModule('/src/lyrics/LyricsHeader.tsx');
  const props = {
    urn: 'soundcloud:tracks:1',
    isLocal: false,
    hasVideo: false,
    tab: 'lyrics',
    rightPanelOpen: true,
    visualizerEnabled: false,
    onOpenQuote: () => {},
    onSelectTab: () => {},
    onTogglePanel: () => {},
    onClose: () => {},
  };

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(LyricsHeader, props));
    assert.match(html, /class="ly-head is-mobile"/);
    assert.doesNotMatch(html, /aria-label="Hide panel"/);
    assert.match(html, /role="tab"/);
    const cluster = html.indexOf('ly-head__cluster');
    const tabs = html.indexOf('ly-head__tabs');
    const close = html.indexOf('ly-head__close');
    assert.ok(cluster >= 0 && cluster < tabs && tabs < close, 'media buttons sit left of the tabs');
    assert.match(html, /data-ui="lyrics-quote-card"/);
  } finally {
    mobile.setMobileUi(false);
  }

  const desktop = renderToStaticMarkup(createElement(LyricsHeader, props));
  assert.match(desktop, /aria-label="Hide panel"/);
  assert.doesNotMatch(desktop, /is-mobile/);

  const quoteSrc = readFileSync(
    new URL('../src/lyrics/QuoteCardModal.tsx', import.meta.url),
    'utf8',
  );
  assert.match(quoteSrc, /zIndex=\{200\}/);
  const quoteCss = readFileSync(
    new URL('../src/lyrics/QuoteCardModal.css', import.meta.url),
    'utf8',
  );
  assert.match(
    quoteCss,
    /@media \(max-width: 720px\)[\s\S]*?grid-template-columns:\s*minmax\(0, 1fr\)/,
  );
});

test('mobile offline list uses history style rows without columns', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.offline_list', {
    section: 'downloaded',
    selection_key: null,
    sortable: false,
    likes_section: false,
    items: ['soundcloud:tracks:5'],
    total: 1,
  });
  apply(store, 'offline_track:soundcloud:tracks:5', {
    urn: 'soundcloud:tracks:5',
    title: 'Offline Track',
    artist: 'Artist',
    artist_urn: null,
    artist_route: null,
    artwork_raw: null,
    rating: null,
    has_video: false,
    cached: true,
    liked: false,
    stage: null,
    forging: false,
    truncated: false,
    bytes: 1000,
    duration_ms: 120000,
    stub: false,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MobileOfflineList } = await vite.ssrLoadModule('/src/offline/MobileOfflineList.tsx');
  const html = renderToStaticMarkup(createElement(MobileOfflineList));

  assert.match(html, /class="lib-hrow"/);
  assert.match(html, /data-ui="track-title"[^>]*>Offline Track</);
  assert.doesNotMatch(html, /off-list__head/);
  assert.doesNotMatch(html, /data-ui="track-columns"/);
});

test('mobile now playing puts queue on top and like/download beside the title', async () => {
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
    store.apply({ key: 'settings.core', version: 5001, value: { language: 'en' } });
    store.apply({
      key: 'ui.player_track',
      version: 5002,
      value: {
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
      },
    });
    store.apply({
      key: 'ui.player_reactions',
      version: 5003,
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
    const html = renderToStaticMarkup(
      createElement(MobileNowPlaying, { open: true, onClose: () => {} }),
    );

    const topIdx = html.indexOf('class="mnp-top"');
    const queueIdx = html.indexOf('mnp-queue');
    const infoIdx = html.indexOf('class="mnp-info"');
    const seekIdx = html.indexOf('class="mnp-seek"');
    const actionsIdx = html.indexOf('class="mnp-actions"');
    assert.ok(topIdx >= 0 && queueIdx > topIdx && queueIdx < infoIdx, 'queue button in top bar');
    const info = html.slice(infoIdx, seekIdx);
    const downloadIdx = info.indexOf('data-ui="player-download"');
    const likeIdx = info.indexOf('data-ui="player-like"');
    assert.ok(downloadIdx >= 0 && likeIdx > downloadIdx, 'like sits right of download');
    const actions = html.slice(actionsIdx);
    assert.doesNotMatch(actions, /data-ui="player-like"/);
    assert.doesNotMatch(actions, /data-ui="player-download"/);
    assert.doesNotMatch(actions, /class="mnp-queue"/);
  } finally {
    await portalVite.close();
  }
});

test('mobile now playing does not switch the window to fullscreen', () => {
  const src = readFileSync(new URL('../src/player/MobileNowPlaying.tsx', import.meta.url), 'utf8');
  assert.doesNotMatch(src, /set_fullscreen/);
});

test('moments rail includes previous and next controls and the next peek', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MomentsStage } = await vite.ssrLoadModule('/src/moments/MomentsStage.tsx');
  const card = {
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
  };
  const html = renderToStaticMarkup(
    createElement(MomentsStage, {
      current: card,
      next: {
        urn: 'soundcloud:tracks:201',
        title: 'Next Track',
        cover_raw: null,
      },
      rail: [
        { urn: 'soundcloud:tracks:199', state: 'past' },
        { urn: card.urn, state: 'current' },
        { urn: 'soundcloud:tracks:201', state: 'future' },
      ],
      direction: 0,
      canPrev: true,
      canNext: true,
      onStep: () => {},
      onToggle: () => {},
    }),
  );
  assert.match(html, /data-ui="moments-rail"/);
  assert.match(html, /mo-rail__live/);
  assert.match(html, /mo-rail__btn/);
  assert.match(html, /class="mo-peek"/);

  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  mobile.setMobileUi(true);
  try {
    const mobileHtml = renderToStaticMarkup(
      createElement(MomentsStage, {
        current: card,
        next: {
          urn: 'soundcloud:tracks:201',
          title: 'Next Track',
          cover_raw: null,
        },
        rail: [
          { urn: 'soundcloud:tracks:199', state: 'past' },
          { urn: card.urn, state: 'current' },
          { urn: 'soundcloud:tracks:201', state: 'future' },
        ],
        direction: 0,
        canPrev: true,
        canNext: true,
        onStep: () => {},
        onToggle: () => {},
      }),
    );
    assert.match(mobileHtml, /data-ui="moments-rail"/);
    assert.match(mobileHtml, /mo-rail__live/);
    assert.doesNotMatch(mobileHtml, /mo-rail__btn/);
  } finally {
    mobile.setMobileUi(false);
  }
});

test('mobile moments drops the heading and moves filters to the bottom', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { MomentsPage } = await vite.ssrLoadModule('/src/moments/MomentsPage.tsx');

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(MomentsPage));
    assert.doesNotMatch(html, /mo-top__title/);
    assert.doesNotMatch(html, /data-ui="moments-volume"/);
    assert.doesNotMatch(html, /mo-vol/);
    const bodyIdx = html.indexOf('class="mo-body"');
    const filtersIdx = html.indexOf('data-ui="moments-filters"');
    assert.ok(bodyIdx > 0 && filtersIdx > bodyIdx, 'filters sit below the stage');
  } finally {
    mobile.setMobileUi(false);
  }

  const desktop = renderToStaticMarkup(createElement(MomentsPage));
  assert.match(desktop, /class="mo-top__title"/);
  assert.doesNotMatch(desktop, /data-ui="moments-filters"/);
  assert.doesNotMatch(desktop, /data-ui="moments-volume"/);
  assert.doesNotMatch(desktop, /mo-vol/);
});

test('mobile offline empty state matches the comments empty style', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.offline_list', {
    section: 'downloaded',
    selection_key: null,
    sortable: false,
    likes_section: false,
    items: [],
    total: 0,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MobileOfflineList } = await vite.ssrLoadModule('/src/offline/MobileOfflineList.tsx');
  const html = renderToStaticMarkup(createElement(MobileOfflineList));

  assert.match(html, /class="off-empty"/);
  assert.doesNotMatch(html, /ui-empty/);
});

test('mobile playlist hides the find-in-playlist field', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.playlist_tracks', {
    urn: 'soundcloud:playlists:1',
    selection_key: null,
    loading: false,
    more: false,
    fetching_more: false,
    sort: 'default',
    query: '',
    searching: false,
    total_loaded: 0,
    reorderable: false,
    can_save_order: false,
    is_owner: false,
    tracks: [],
    notice: null,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { PlaylistTrackSection } = await vite.ssrLoadModule(
    '/src/playlist/PlaylistTrackSection.tsx',
  );

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(PlaylistTrackSection));
    assert.doesNotMatch(html, /pl-filter/);
    assert.match(html, /pl-sort-btn/);
  } finally {
    mobile.setMobileUi(false);
  }

  const desktop = renderToStaticMarkup(createElement(PlaylistTrackSection));
  assert.match(desktop, /pl-filter__input/);
});

test('mobile row menu opens as a bottom sheet', async () => {
  const portalVite = await createUiVite([
    {
      name: 'inline-portal',
      enforce: 'pre',
      transform(code, id) {
        if (id.endsWith('/menu/DesktopContextMenu.tsx') || id.endsWith('/ui/MobileSheet.tsx')) {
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
    store.apply({ key: 'settings.core', version: 6001, value: { language: 'en' } });
    store.apply({
      key: 'ui.context_menu',
      version: 6002,
      value: {
        id: 1,
        x: 300,
        y: 900,
        above: false,
        header: { title: 'Mobile Track', subtitle: 'Artist', cover_raw: null },
        groups: [
          {
            id: 'main',
            items: [
              {
                id: 'play',
                icon: 'play',
                label_key: 'menuPlay',
                label_arg: null,
                active: false,
                danger: false,
                disabled: false,
              },
            ],
          },
        ],
      },
    });
    const { ensureLocale } = await portalVite.ssrLoadModule('/src/i18n/index.ts');
    await ensureLocale('en');
    const { TrackContextMenuHost } = await portalVite.ssrLoadModule(
      '/src/menu/TrackContextMenuHost.tsx',
    );
    const mobile = await portalVite.ssrLoadModule('/src/core/mobile.ts');

    mobile.setMobileUi(true);
    try {
      const html = renderToStaticMarkup(createElement(TrackContextMenuHost));
      assert.match(html, /data-ui="context-menu-sheet"/);
      assert.match(html, /tcm-sheet__panel/);
      assert.match(html, /data-ui="menu-item"/);
    } finally {
      mobile.setMobileUi(false);
    }

    const desktop = renderToStaticMarkup(createElement(TrackContextMenuHost));
    assert.match(desktop, /data-ui="context-menu"/);
    assert.doesNotMatch(desktop, /tcm-sheet/);
  } finally {
    await portalVite.close();
  }
});

test('mobile rows carry an ellipsis menu button', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'ui.offline_list', {
    section: 'downloaded',
    selection_key: null,
    sortable: false,
    likes_section: false,
    items: ['soundcloud:tracks:5'],
    total: 1,
  });
  apply(store, 'offline_track:soundcloud:tracks:5', {
    urn: 'soundcloud:tracks:5',
    title: 'Offline Track',
    artist: 'Artist',
    artist_urn: null,
    artist_route: null,
    artwork_raw: null,
    rating: null,
    has_video: false,
    cached: true,
    liked: false,
    stage: null,
    forging: false,
    truncated: false,
    bytes: 1000,
    duration_ms: 120000,
    stub: false,
  });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { MobileOfflineList } = await vite.ssrLoadModule('/src/offline/MobileOfflineList.tsx');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');

  mobile.setMobileUi(true);
  let offline = '';
  try {
    offline = renderToStaticMarkup(createElement(MobileOfflineList));
  } finally {
    mobile.setMobileUi(false);
  }
  assert.match(offline, /data-ui="row-menu"/);

  const { LibraryTrackRow } = await vite.ssrLoadModule('/src/library/LibraryTrackRow.tsx');
  const props = {
    item: {
      key: 'k',
      urn: 'soundcloud:tracks:9',
      title: 'Row Track',
      artist: 'Artist',
      artist_urn: null,
      artist_route: null,
      album_id: null,
      cover_raw: null,
      duration_ms: 120000,
      plays: null,
      likes: null,
      age: null,
      genre: null,
      rating: null,
      has_video: false,
      superliked: false,
      heard: false,
    },
    index: 0,
    source: 'likes',
  };

  mobile.setMobileUi(true);
  try {
    const html = renderToStaticMarkup(createElement(LibraryTrackRow, props));
    assert.match(html, /data-ui="row-menu"/);
  } finally {
    mobile.setMobileUi(false);
  }

  const desktop = renderToStaticMarkup(createElement(LibraryTrackRow, props));
  assert.doesNotMatch(desktop, /data-ui="row-menu"/);
});

test('theme try bar and banner have no countdown', () => {
  const hosts = readFileSync(new URL('../src/shell/ShellHosts.tsx', import.meta.url), 'utf8');
  assert.doesNotMatch(hosts, /remaining_secs/);
  const catalog = readFileSync(
    new URL('../src/settings/appearance/ThemeCatalogCard.tsx', import.meta.url),
    'utf8',
  );
  assert.doesNotMatch(catalog, /remaining_secs/);
});

test('mobile star tabs drop the heading and center the tabs', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { StarHeader } = await vite.ssrLoadModule('/src/star/StarHeader.tsx');

  mobile.setMobileUi(true);
  try {
    for (const tab of ['star', 'style', 'tags', 'gift']) {
      const html = renderToStaticMarkup(createElement(StarHeader, { tab, onTabChange: () => {} }));
      assert.match(html, /class="sp-header is-tabs-only"/, tab);
      assert.doesNotMatch(html, /sp-header__title/, tab);
    }
  } finally {
    mobile.setMobileUi(false);
  }

  for (const tab of ['star', 'style', 'tags', 'gift']) {
    const desktop = renderToStaticMarkup(createElement(StarHeader, { tab, onTabChange: () => {} }));
    assert.match(desktop, /sp-header__title/, tab);
    assert.doesNotMatch(desktop, /is-tabs-only/, tab);
  }
});

test('home lyrics collapse to zero height when there is no active lyric line', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const urn = 'soundcloud:tracks:424242';
  apply(store, 'ui.player_track', { urn });
  apply(store, 'lyrics.active', { track: urn, line: -1 });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  const { LyricCurrent, LyricNext, LyricInline } = await vite.ssrLoadModule(
    '/src/home/DeckLyrics.tsx',
  );

  const current = renderToStaticMarkup(createElement(LyricCurrent));
  assert.match(current, /data-ui="deck-lyric-current"[^>]*data-empty="true"/);
  assert.doesNotMatch(current, /deck-lyric-big/);
  const next = renderToStaticMarkup(createElement(LyricNext));
  assert.match(next, /data-ui="deck-lyric-next"[^>]*data-empty="true"/);
  assert.doesNotMatch(next, /dk-lyric-sub/);
  const inline = renderToStaticMarkup(createElement(LyricInline));
  assert.match(inline, /data-ui="deck-lyrics"[^>]*data-empty="true"/);

  const css = readFileSync(new URL('../src/home/DeckLyrics.css', import.meta.url), 'utf8');
  assert.match(css, /\.dk-lyric-cur\[data-empty="true"\][\s\S]*?grid-template-rows:\s*0fr/);
  assert.match(css, /\.dk-lyric-next\[data-empty="true"\][\s\S]*?grid-template-rows:\s*0fr/);
  assert.match(css, /\.dk-lyric-inline\[data-empty="true"\][\s\S]*?height:\s*0/);

  apply(store, 'ui.shell', { lyrics_open: false });
  apply(store, 'lyrics.active', { track: urn, rev: 1, line: 0 });
  apply(store, `lyrics:${urn}`, {
    status: 'synced',
    rev: 1,
    polling: false,
    source: 'lrclib',
    language: null,
    own: false,
    lrclib_id: null,
    unsynced: false,
    plain: null,
    lines: [
      {
        time: 0,
        text: '',
        pause: true,
        duration: 3,
        words: false,
        marks: [
          { t: 0, p: 0 },
          { t: 3, p: 1 },
        ],
      },
      {
        time: 3,
        text: 'Hello world',
        pause: false,
        duration: null,
        words: false,
        marks: [
          { t: 3, p: 0 },
          { t: 5, p: 1 },
        ],
      },
    ],
    has_words: false,
    offset: 0,
    edit: 'paste',
    align_status: null,
    align_requesting: false,
  });

  const pauseCurrent = renderToStaticMarkup(createElement(LyricCurrent));
  assert.match(pauseCurrent, /data-ui="deck-lyric-pause"/);
  assert.match(pauseCurrent, /♪♪♪/);
  assert.match(pauseCurrent, /dk-pause__fill/);
  const pauseInline = renderToStaticMarkup(createElement(LyricInline));
  assert.match(pauseInline, /data-ui="deck-lyric-pause"/);
  assert.match(pauseInline, /dk-pause--inline/);
  assert.match(pauseInline, /Hello world/);
});

test('profile style uses a readable active tab and a circular aura ring', () => {
  const starCss = readFileSync(new URL('../src/star/star.css', import.meta.url), 'utf8');
  const active = starCss.match(/\.sp-header__tab\.is-active \{([^}]*)\}/)?.[1] ?? '';
  assert.match(active, /color:\s*var\(--color-accent-contrast\)/);

  const styleCss = readFileSync(
    new URL('../src/star/profile-style/profile-style.css', import.meta.url),
    'utf8',
  );
  const ring = styleCss.match(/\.ps-av-ring \{([^}]*)\}/)?.[1] ?? '';
  const inner = styleCss.match(/\.ps-av-ring__inner \{([^}]*)\}/)?.[1] ?? '';
  assert.match(ring, /border-radius:\s*999px/);
  assert.match(inner, /border-radius:\s*999px/);
});
