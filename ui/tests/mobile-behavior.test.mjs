import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { act, createElement } from 'react';
import { createUiVite } from './harness.mjs';
import { findElement, installMiniDom, MiniEvent } from './mini-dom.mjs';

const doc = installMiniDom();

let vite;
let sliceVersion = 7000;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function makeTestRoots() {
  const previous = doc.getElementById('portal-root');
  if (previous) previous.remove();
  const mountRoot = doc.createElement('div');
  mountRoot.id = 'test-root';
  doc.body.appendChild(mountRoot);
  const portalRoot = doc.createElement('div');
  portalRoot.id = 'portal-root';
  doc.body.appendChild(portalRoot);
  return {
    mountRoot,
    portalRoot,
    cleanup() {
      mountRoot.remove();
      portalRoot.remove();
    },
  };
}

function controlTimers(delays) {
  const pending = new Map();
  const realSetTimeout = globalThis.setTimeout;
  const realClearTimeout = globalThis.clearTimeout;
  let nextId = 500000;
  globalThis.setTimeout = (callback, delay, ...args) => {
    if (!delays.includes(delay)) return realSetTimeout(callback, delay, ...args);
    const id = nextId++;
    pending.set(id, { callback, delay, args });
    return id;
  };
  globalThis.clearTimeout = (id) => {
    if (pending.delete(id)) return;
    realClearTimeout(id);
  };
  return {
    pending,
    async fire(delay) {
      const entry = [...pending.entries()].find(([, timer]) => timer.delay === delay);
      assert.ok(entry, `expected a pending ${delay}ms timer`);
      pending.delete(entry[0]);
      await act(async () => {
        entry[1].callback(...entry[1].args);
      });
    },
    restore() {
      globalThis.setTimeout = realSetTimeout;
      globalThis.clearTimeout = realClearTimeout;
    },
  };
}

function pointer(type, overrides = {}) {
  return new MiniEvent(type, {
    bubbles: true,
    pointerId: 1,
    pointerType: 'touch',
    button: 0,
    clientX: 40,
    clientY: 100,
    ...overrides,
  });
}

async function mount(element, container) {
  const { createRoot } = await import('react-dom/client');
  const root = createRoot(container);
  await act(async () => {
    root.render(element);
  });
  return root;
}

function sheetParts(portalRoot, dataUi) {
  const panel = findElement(portalRoot, (element) => element.getAttribute('data-ui') === dataUi);
  assert.ok(panel);
  const grab = findElement(panel, (element) =>
    element.className.split(/\s+/).includes('msheet__grab'),
  );
  assert.ok(grab);
  panel.getBoundingClientRect = () => ({
    left: 0,
    top: 0,
    right: 400,
    bottom: 400,
    width: 400,
    height: 400,
  });
  return { panel, grab };
}

test('MobileSheet dismisses on a downward drag and reports onClosed after the close timer', async () => {
  const { MobileSheet } = await vite.ssrLoadModule('/src/ui/MobileSheet.tsx');
  const timers = controlTimers([300, 320, 340, 360]);
  const calls = { close: 0, closed: 0 };
  const { mountRoot, portalRoot, cleanup } = makeTestRoots();
  const root = await mount(
    createElement(
      MobileSheet,
      {
        open: true,
        onClose: () => {
          calls.close += 1;
        },
        onClosed: () => {
          calls.closed += 1;
        },
        dataUi: 'behavior-sheet',
      },
      createElement('div', null, 'sheet body'),
    ),
    mountRoot,
  );
  try {
    globalThis.window.innerHeight = 800;
    const { panel, grab } = sheetParts(portalRoot, 'behavior-sheet');
    await act(async () => {
      grab.dispatchEvent(pointer('pointerdown', { clientY: 100 }));
    });
    await act(async () => {
      panel.dispatchEvent(pointer('pointermove', { clientY: 320 }));
    });
    await act(async () => {
      panel.dispatchEvent(pointer('pointerup', { clientY: 320 }));
    });
    assert.equal(calls.close, 1);
    assert.equal(panel.capturedPointers.has(1), false);
    assert.equal(panel.getAttribute('data-state'), 'closing');

    await act(async () => {
      root.render(
        createElement(
          MobileSheet,
          {
            open: false,
            onClose: () => {
              calls.close += 1;
            },
            onClosed: () => {
              calls.closed += 1;
            },
            dataUi: 'behavior-sheet',
          },
          createElement('div', null, 'sheet body'),
        ),
      );
    });
    await timers.fire(300);
    assert.equal(calls.closed, 1);
    const remaining = findElement(
      portalRoot,
      (element) => element.getAttribute('data-ui') === 'behavior-sheet',
    );
    assert.equal(Boolean(remaining), false);
  } finally {
    await act(async () => {
      root.unmount();
    });
    timers.restore();
    cleanup();
  }
});

test('MobileSheet pointercancel snaps the drag back without dismissing', async () => {
  const { MobileSheet } = await vite.ssrLoadModule('/src/ui/MobileSheet.tsx');
  const timers = controlTimers([300, 320, 340, 360]);
  let closed = 0;
  const { mountRoot, portalRoot, cleanup } = makeTestRoots();
  const root = await mount(
    createElement(
      MobileSheet,
      {
        open: true,
        onClose: () => {
          closed += 1;
        },
        dataUi: 'cancel-sheet',
      },
      createElement('div', null, 'sheet body'),
    ),
    mountRoot,
  );
  try {
    globalThis.window.innerHeight = 800;
    const { panel, grab } = sheetParts(portalRoot, 'cancel-sheet');
    await act(async () => {
      grab.dispatchEvent(pointer('pointerdown', { clientY: 100 }));
    });
    await act(async () => {
      panel.dispatchEvent(pointer('pointermove', { clientY: 280 }));
    });
    assert.equal(panel.capturedPointers.has(1), true);
    assert.match(panel.style.transform, /translate3d/);

    await act(async () => {
      panel.dispatchEvent(pointer('pointercancel', { clientY: 280 }));
    });
    assert.equal(closed, 0);
    assert.equal(panel.capturedPointers.has(1), false);
    assert.equal(panel.style.transform, 'translate3d(0, 0, 0)');

    await timers.fire(340);
    assert.equal(panel.style.transform, '');
    assert.equal(closed, 0);
  } finally {
    await act(async () => {
      root.unmount();
    });
    timers.restore();
    cleanup();
  }
});

test('nested back handlers close the topmost sheet first and then the next one', async () => {
  const { MobileSheet } = await vite.ssrLoadModule('/src/ui/MobileSheet.tsx');
  const timers = controlTimers([300, 320, 340, 360]);
  const closed = [];
  const { mountRoot, portalRoot, cleanup } = makeTestRoots();
  void portalRoot;
  const root = await mount(
    createElement(
      'div',
      null,
      createElement(
        MobileSheet,
        {
          open: true,
          onClose: () => closed.push('first'),
          dataUi: 'first-sheet',
        },
        'first',
      ),
      createElement(
        MobileSheet,
        {
          open: true,
          onClose: () => closed.push('second'),
          dataUi: 'second-sheet',
        },
        'second',
      ),
    ),
    mountRoot,
  );
  try {
    assert.equal(typeof globalThis.window.__scdBack, 'function');
    await act(async () => {
      assert.equal(globalThis.window.__scdBack(), true);
    });
    assert.deepEqual(closed, ['second']);

    await act(async () => {
      assert.equal(globalThis.window.__scdBack(), true);
    });
    assert.deepEqual(closed, ['second', 'first']);
  } finally {
    await act(async () => {
      root.unmount();
    });
    timers.restore();
    cleanup();
  }
});

test('touch taps on the like button toggle like even when the browser drops click', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  store.apply({
    key: 'settings.core',
    version: ++sliceVersion,
    value: { language: 'en' },
  });
  store.apply({
    key: 'ui.player_reactions',
    version: ++sliceVersion,
    value: {
      urn: 'soundcloud:tracks:42',
      usable: true,
      liked: false,
      superliked: false,
      disliked: false,
    },
  });
  await ensureLocale('en');
  const { LikeBtn } = await vite.ssrLoadModule('/src/player/PlayerReactions.tsx');
  const calls = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    calls.push({ url: String(url), body: init?.body ? JSON.parse(init.body) : null });
    return { ok: true, json: async () => true };
  };
  const { mountRoot, cleanup } = makeTestRoots();
  const root = await mount(createElement(LikeBtn), mountRoot);
  try {
    const button = findElement(
      mountRoot,
      (element) => element.getAttribute('data-ui') === 'player-like',
    );
    assert.ok(button);
    const touch = (type) =>
      new MiniEvent(type, {
        bubbles: true,
        pointerId: 9,
        pointerType: 'touch',
        button: 0,
        clientX: 20,
        clientY: 30,
      });
    await act(async () => {
      button.dispatchEvent(touch('pointerdown'));
      button.dispatchEvent(touch('pointerup'));
    });
    assert.equal(calls.length, 1);
    assert.equal(calls[0].url, '/rpc/ui.like_track');
    assert.deepEqual(calls[0].body, { urn: 'soundcloud:tracks:42', on: true });

    await act(async () => {
      button.dispatchEvent(new MiniEvent('click', { bubbles: true }));
    });
    assert.equal(calls.length, 1, 'the synthetic click after a touch tap is ignored');

    await act(async () => {
      button.dispatchEvent(touch('pointerdown'));
      button.dispatchEvent(touch('pointerup'));
    });
    assert.equal(calls.length, 2, 'another touch tap works without a click event');
  } finally {
    globalThis.fetch = previousFetch;
    await act(async () => {
      root.unmount();
    });
    cleanup();
  }
});

test('repeated likes keep toggling before and after the reaction slice updates', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  store.apply({
    key: 'settings.core',
    version: ++sliceVersion,
    value: { language: 'en' },
  });
  store.apply({
    key: 'ui.player_reactions',
    version: ++sliceVersion,
    value: {
      urn: 'soundcloud:tracks:42',
      usable: true,
      liked: false,
      superliked: false,
      disliked: false,
    },
  });
  await ensureLocale('en');
  const { LikeBtn } = await vite.ssrLoadModule('/src/player/PlayerReactions.tsx');
  const calls = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    calls.push({ url: String(url), body: init?.body ? JSON.parse(init.body) : null });
    return { ok: true, json: async () => true };
  };
  const { mountRoot, cleanup } = makeTestRoots();
  const root = await mount(createElement(LikeBtn), mountRoot);
  try {
    const button = findElement(
      mountRoot,
      (element) => element.getAttribute('data-ui') === 'player-like',
    );
    assert.ok(button);
    const tap = async () => {
      const touch = (type) =>
        new MiniEvent(type, {
          bubbles: true,
          pointerId: 11,
          pointerType: 'touch',
          button: 0,
          clientX: 20,
          clientY: 30,
        });
      await act(async () => {
        button.dispatchEvent(touch('pointerdown'));
        button.dispatchEvent(touch('pointerup'));
        button.dispatchEvent(new MiniEvent('click', { bubbles: true }));
      });
    };

    const applyLiked = async (liked) => {
      await act(async () => {
        store.apply({
          key: 'ui.player_reactions',
          version: ++sliceVersion,
          value: {
            urn: 'soundcloud:tracks:42',
            usable: true,
            liked,
            superliked: false,
            disliked: false,
          },
        });
      });
    };

    await tap();
    assert.deepEqual(calls.at(-1)?.body, { urn: 'soundcloud:tracks:42', on: true });
    assert.equal(button.getAttribute('aria-pressed'), 'true');

    const beforeSecond = calls.length;
    await tap();
    assert.equal(calls.length, beforeSecond + 1, 'second like tap sends its request');
    assert.deepEqual(calls.at(-1)?.body, { urn: 'soundcloud:tracks:42', on: false });
    assert.equal(button.getAttribute('aria-pressed'), 'false');

    await applyLiked(false);

    const beforeThird = calls.length;
    await tap();
    assert.equal(calls.length, beforeThird + 1, 'later like taps keep working');
    assert.deepEqual(calls.at(-1)?.body, { urn: 'soundcloud:tracks:42', on: true });
    assert.equal(button.getAttribute('aria-pressed'), 'true');

    await applyLiked(true);
    await tap();
    assert.deepEqual(calls.at(-1)?.body, { urn: 'soundcloud:tracks:42', on: false });
    assert.equal(button.getAttribute('aria-pressed'), 'false');
  } finally {
    globalThis.fetch = previousFetch;
    await act(async () => {
      root.unmount();
    });
    cleanup();
  }
});

test('a player bar swipe does not swallow the next like tap', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  store.apply({
    key: 'settings.core',
    version: ++sliceVersion,
    value: { language: 'en' },
  });
  store.apply({
    key: 'cache.saved',
    version: ++sliceVersion,
    value: { urns: [] },
  });
  store.apply({
    key: 'ui.player_track',
    version: ++sliceVersion,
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
    version: ++sliceVersion,
    value: {
      urn: 'soundcloud:tracks:42',
      usable: true,
      liked: false,
      superliked: false,
      disliked: false,
    },
  });
  await ensureLocale('en');
  const { MobilePlayerBar } = await vite.ssrLoadModule('/src/player/MobilePlayerBar.tsx');
  const calls = [];
  const previousFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    if (String(url) === '/rpc/ui.like_track') {
      calls.push({ url: String(url), body: init?.body ? JSON.parse(init.body) : null });
    }
    return { ok: true, json: async () => true };
  };
  const { mountRoot, cleanup } = makeTestRoots();
  mobile.setMobileUi(true);
  const root = await mount(createElement(MobilePlayerBar), mountRoot);
  try {
    const bar = findElement(
      mountRoot,
      (element) => element.getAttribute('data-ui') === 'mobile-player-bar',
    );
    assert.ok(bar);
    const pointer = (type, overrides = {}) =>
      new MiniEvent(type, {
        bubbles: true,
        pointerId: 3,
        pointerType: 'mouse',
        button: 0,
        clientX: 100,
        clientY: 100,
        ...overrides,
      });
    await act(async () => {
      bar.dispatchEvent(pointer('pointerdown'));
      bar.dispatchEvent(pointer('pointermove', { clientX: 100, clientY: 40 }));
      bar.dispatchEvent(pointer('pointerup', { clientX: 100, clientY: 40 }));
    });

    const like = findElement(
      mountRoot,
      (element) => element.getAttribute('data-ui') === 'player-like',
    );
    assert.ok(like);
    await act(async () => {
      like.dispatchEvent(pointer('pointerdown', { clientX: 10, clientY: 20 }));
      like.dispatchEvent(pointer('pointerup', { clientX: 10, clientY: 20 }));
      like.dispatchEvent(new MiniEvent('click', { bubbles: true }));
    });
    assert.equal(calls.length, 1, JSON.stringify(calls));
    assert.equal(calls[0].url, '/rpc/ui.like_track');
    assert.deepEqual(calls[0].body, { urn: 'soundcloud:tracks:42', on: true });
  } finally {
    globalThis.fetch = previousFetch;
    await act(async () => {
      root.unmount();
    });
    mobile.setMobileUi(false);
    cleanup();
  }
});

test('mobile context menu renders through the real portal and follows mobile mode', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { TrackContextMenuHost } = await vite.ssrLoadModule('/src/menu/TrackContextMenuHost.tsx');
  store.apply({
    key: 'settings.core',
    version: ++sliceVersion,
    value: { language: 'en' },
  });
  store.apply({
    key: 'ui.context_menu',
    version: ++sliceVersion,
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
  await ensureLocale('en');
  const { mountRoot, portalRoot, cleanup } = makeTestRoots();
  mobile.setMobileUi(true);
  const root = await mount(createElement(TrackContextMenuHost), mountRoot);
  try {
    assert.ok(
      findElement(portalRoot, (element) =>
        element.className.split(/\s+/).includes('tcm-sheet__panel'),
      ),
    );
    assert.ok(
      findElement(
        portalRoot,
        (element) => element.getAttribute('data-ui') === 'context-menu-sheet',
      ),
    );
    assert.ok(
      findElement(portalRoot, (element) => element.getAttribute('data-ui') === 'menu-item'),
    );
  } finally {
    await act(async () => {
      root.unmount();
    });
    mobile.setMobileUi(false);
    cleanup();
  }
});
