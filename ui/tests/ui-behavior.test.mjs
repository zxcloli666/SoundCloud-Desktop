import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { act, createElement, useEffect } from 'react';
import { createUiVite } from './harness.mjs';
import { findTag, installMiniDom, MiniEvent } from './mini-dom.mjs';

const document = installMiniDom();

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function mountContainer() {
  const container = document.createElement('div');
  document.body.appendChild(container);
  return container;
}

test('SafeImg walks every source and retries only the last one with a real useEffect', async () => {
  const { createRoot } = await import('react-dom/client');
  const { SafeImg } = await vite.ssrLoadModule('/src/ui/SafeImg.tsx');
  const pending = new Map();
  let nextTimer = 100000;
  const realSetTimeout = globalThis.setTimeout;
  const realClearTimeout = globalThis.clearTimeout;
  const retryDelays = new Set([400, 1200, 2500]);
  globalThis.setTimeout = (callback, delay, ...args) => {
    if (!retryDelays.has(delay)) return realSetTimeout(callback, delay, ...args);
    const id = nextTimer++;
    pending.set(id, { callback, delay, args });
    return id;
  };
  globalThis.clearTimeout = (id) => {
    if (pending.delete(id)) return;
    realClearTimeout(id);
  };

  const container = mountContainer();
  const root = createRoot(container);
  const fallback = createElement('span', { className: 'fb' }, 'fallback');
  const props = {
    src: 'https://images.scnative.dev/x-target/YXJ0',
    fallbackSrc: '/m/img/secondary',
    alt: '',
    fallback,
  };
  const pendingDelays = () => [...pending.values()].map((timer) => timer.delay);
  const fireRetry = async () => {
    const next = pending.entries().next().value;
    assert.ok(next, 'expected a retry timer');
    pending.delete(next[0]);
    await act(async () => {
      next[1].callback(...next[1].args);
    });
  };

  try {
    await act(async () => {
      root.render(createElement(SafeImg, props));
    });
    assert.equal(findTag(container, 'img')?.getAttribute('src'), props.src);
    assert.deepEqual(pendingDelays(), []);

    await act(async () => {
      findTag(container, 'img')?.dispatchEvent(new MiniEvent('error'));
    });
    assert.equal(findTag(container, 'img')?.getAttribute('src'), props.fallbackSrc);
    assert.deepEqual(pendingDelays(), [], 'intermediate fallback is tried before retrying');

    await act(async () => {
      findTag(container, 'img')?.dispatchEvent(new MiniEvent('error'));
    });
    assert.equal(
      findTag(container, 'img')?.getAttribute('src'),
      'https://images.scnative.space/x-target/YXJ0',
    );
    assert.deepEqual(pendingDelays(), [], 'last source is not retried before failing');

    await act(async () => {
      findTag(container, 'img')?.dispatchEvent(new MiniEvent('error'));
    });
    assert.equal(findTag(container, 'img'), null);
    assert.match(container.textContent, /fallback/);
    assert.deepEqual(pendingDelays(), [400]);

    for (const [index, delay] of [1200, 2500].entries()) {
      await fireRetry();
      assert.equal(
        findTag(container, 'img')?.getAttribute('src'),
        'https://images.scnative.space/x-target/YXJ0',
        'retry must keep using the last source',
      );
      await act(async () => {
        findTag(container, 'img')?.dispatchEvent(new MiniEvent('error'));
      });
      assert.deepEqual(pendingDelays(), [delay], `retry backoff step ${index + 2}`);
    }

    await fireRetry();
    await act(async () => {
      findTag(container, 'img')?.dispatchEvent(new MiniEvent('error'));
    });
    assert.equal(findTag(container, 'img'), null);
    assert.match(container.textContent, /fallback/);
    assert.deepEqual(pendingDelays(), [], 'exhausted retries stay on fallback');

    await act(async () => {
      root.unmount();
    });
  } finally {
    globalThis.setTimeout = realSetTimeout;
    globalThis.clearTimeout = realClearTimeout;
    document.body.removeChild(container);
  }
});

test('useT updates mobile strings without remounting when mobile UI is toggled', async () => {
  const { createRoot } = await import('react-dom/client');
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  store.apply({ key: 'settings.core', version: 9001, value: { language: 'en' } });
  await i18n.ensureLocale('en');
  mobile.setMobileUi(false);

  let mounts = 0;
  // biome-ignore lint/correctness/noComponentHookFactories: test probe renders with the Vite-loaded i18n module
  function Probe() {
    useEffect(() => {
      mounts += 1;
    }, []);
    const t = i18n.useT();
    return createElement('span', { 'data-ui': 'probe' }, t('discChartsTitle'));
  }

  const container = mountContainer();
  const root = createRoot(container);
  try {
    await act(async () => {
      root.render(createElement(Probe));
    });
    assert.equal(container.textContent, 'Desktop Top Charts');
    assert.equal(mounts, 1);

    await act(async () => {
      mobile.setMobileUi(true);
    });
    assert.equal(container.textContent, 'Top Charts');
    assert.equal(mounts, 1, 'mobile toggle must not remount the subscriber');

    await act(async () => {
      mobile.setMobileUi(false);
    });
    assert.equal(container.textContent, 'Desktop Top Charts');
    assert.equal(mounts, 1);
  } finally {
    await act(async () => {
      root.unmount();
    });
    mobile.setMobileUi(false);
    document.body.removeChild(container);
  }
});

test('imageProxyUrl encodes x-target base64 so slashes in the payload stay in the path', async () => {
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { imageProxyUrl, IMAGE_UPSTREAM } = await vite.ssrLoadModule('/src/ui/media.ts');
  mobile.setMobileUi(true);
  try {
    const raw = 'https://i1.sndcdn.com/artworks-abc-t500x500.jpg?x=???';
    const sized = raw.replace('-t500x500.', '-t300x300.');
    assert.ok(btoa(sized).includes('/'));
    const url = imageProxyUrl(raw, 't300x300');
    const prefix = `${IMAGE_UPSTREAM}/x-target/`;
    assert.ok(url?.startsWith(prefix));
    const encoded = url.slice(prefix.length);
    assert.equal(encoded.includes('/'), false);
    assert.equal(encoded.includes('+'), false);
    assert.equal(decodeURIComponent(encoded), btoa(sized));
  } finally {
    mobile.setMobileUi(false);
  }
});
