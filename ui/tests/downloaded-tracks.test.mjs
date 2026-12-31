import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { act, createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';
import { findElement, installMiniDom, MiniEvent } from './mini-dom.mjs';

const doc = installMiniDom();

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

async function mount(element, container) {
  const { createRoot } = await import('react-dom/client');
  const root = createRoot(container);
  await act(async () => {
    root.render(element);
  });
  return root;
}

function mountRoot() {
  const container = doc.createElement('div');
  doc.body.appendChild(container);
  return container;
}

function findMark(container) {
  return findElement(container, (element) => element.getAttribute('data-ui') === 'downloaded-mark');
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

test('downloaded tracks update their check mark from the live cache.saved slice', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'cache.saved', { urns: [] });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');

  const { TrackRow } = await vite.ssrLoadModule('/src/ui/TrackRow.tsx');
  const props = {
    cover: null,
    title: 'Saved Track',
    subtitle: 'Artist',
    onPlay: () => {},
  };
  const container = mountRoot();
  const root = await mount(
    createElement(TrackRow, { ...props, urn: 'soundcloud:tracks:1' }),
    container,
  );
  try {
    assert.equal(findMark(container), null);

    await act(async () => {
      apply(store, 'cache.saved', { urns: ['soundcloud:tracks:1', 'soundcloud:tracks:2'] });
    });
    const mark = findMark(container);
    assert.ok(mark);
    assert.equal(mark.getAttribute('aria-label'), 'Downloaded');

    await act(async () => {
      root.render(createElement(TrackRow, { ...props, urn: 'soundcloud:tracks:3' }));
    });
    assert.equal(findMark(container), null);

    await act(async () => {
      apply(store, 'cache.saved', { urns: [] });
    });
    assert.equal(findMark(container), null);
  } finally {
    await act(async () => {
      root.unmount();
    });
    container.remove();
  }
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

test('offline row subtitle shows live download progress and returns to the artist text', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'download:soundcloud:tracks:7', null);
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');

  const { OfflineRowSubtitle } = await vite.ssrLoadModule('/src/offline/OfflineRowSubtitle.tsx');
  const container = mountRoot();
  const root = await mount(
    createElement(OfflineRowSubtitle, {
      urn: 'soundcloud:tracks:7',
      artist: 'Artist Name',
      artistRoute: null,
      forging: false,
    }),
    container,
  );
  try {
    assert.match(container.textContent, /Artist Name/);

    await act(async () => {
      apply(store, 'download:soundcloud:tracks:7', {
        progress: 0.42,
        total: 1000,
        done: 420,
      });
    });
    const fill = findElement(container, (element) =>
      element.className.split(/\s+/).includes('off-row__dl-fill'),
    );
    assert.ok(fill);
    assert.equal(fill.style.transform, 'scaleX(0.42)');

    await act(async () => {
      apply(store, 'download:soundcloud:tracks:7', null);
    });
    assert.match(container.textContent, /Artist Name/);
    assert.equal(
      findElement(container, (element) =>
        element.className.split(/\s+/).includes('off-row__dl-fill'),
      ),
      null,
    );
  } finally {
    await act(async () => {
      root.unmount();
    });
    container.remove();
  }
});

test('mobile player download control reflects saved state without remounting', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  apply(store, 'cache.saved', { urns: [] });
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
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { MobilePlayerBar } = await vite.ssrLoadModule('/src/player/MobilePlayerBar.tsx');
  const container = mountRoot();
  mobile.setMobileUi(true);
  const root = await mount(createElement(MobilePlayerBar), container);
  try {
    const downloadButton = () =>
      findElement(container, (element) => element.getAttribute('data-ui') === 'player-download');
    const before = downloadButton();
    assert.ok(before);
    assert.equal(before.getAttribute('aria-pressed'), 'false');
    assert.equal(before.getAttribute('aria-label'), 'Download');

    await act(async () => {
      apply(store, 'cache.saved', { urns: ['soundcloud:tracks:42'] });
    });
    const afterSave = downloadButton();
    assert.equal(afterSave, before);
    assert.equal(afterSave.getAttribute('aria-pressed'), 'true');
    assert.equal(afterSave.getAttribute('aria-label'), 'Remove download');
  } finally {
    await act(async () => {
      root.unmount();
    });
    mobile.setMobileUi(false);
    container.remove();
  }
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

test('shell toast notifications render through the portal and dismiss via RPC', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  apply(store, 'settings.core', { language: 'en' });
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
  apply(store, 'ui.toasts', [
    {
      id: 77,
      tone: 'info',
      key: 'queue.cleared',
      text: '2',
      badge: null,
      counts: null,
      action_route: null,
      action_key: null,
      action_label: null,
      undo_comment: null,
      undo_playlist: null,
      import_link: null,
    },
  ]);

  const previousFetch = globalThis.fetch;
  const requests = [];
  globalThis.fetch = async (url, init) => {
    requests.push({ url, init });
    return {
      ok: true,
      status: 200,
      statusText: 'OK',
      json: async () => null,
    };
  };
  const { ToastHost } = await vite.ssrLoadModule('/src/shell/ToastHost.tsx');
  const mountContainer = mountRoot();
  const portalRoot = doc.createElement('div');
  portalRoot.id = 'portal-root';
  doc.body.appendChild(portalRoot);
  const root = await mount(createElement(ToastHost), mountContainer);
  try {
    const toast = findElement(portalRoot, (element) => element.getAttribute('data-ui') === 'toast');
    assert.ok(toast);
    assert.equal(toast.getAttribute('data-tone'), 'info');
    assert.match(toast.textContent, /Cleared 2 tracks/);

    const close = findElement(
      toast,
      (element) => element.tagName === 'BUTTON' && element.getAttribute('aria-label') === 'Close',
    );
    assert.ok(close);
    await act(async () => {
      close.dispatchEvent(new MiniEvent('click', { bubbles: true }));
    });
    assert.equal(requests.length, 1);
    assert.equal(requests[0].url, '/rpc/ui.dismiss_toast');
    assert.deepEqual(JSON.parse(requests[0].init.body), { id: 77 });

    await act(async () => {
      apply(store, 'ui.toasts', []);
    });
    assert.equal(
      findElement(portalRoot, (element) => element.getAttribute('data-ui') === 'toast'),
      null,
    );
  } finally {
    await act(async () => {
      root.unmount();
    });
    globalThis.fetch = previousFetch;
    mountContainer.remove();
    portalRoot.remove();
  }
});
