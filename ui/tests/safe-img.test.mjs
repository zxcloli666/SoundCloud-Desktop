import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join, sep as pathSep, relative } from 'node:path';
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

function collectSourceFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...collectSourceFiles(full));
    } else if (entry.name.endsWith('.tsx') || entry.name.endsWith('.ts')) {
      out.push(full);
    }
  }
  return out;
}

test('SafeImg renders img with forwarded props and renders fallback when src is empty', async () => {
  const { SafeImg } = await vite.ssrLoadModule('/src/ui/SafeImg.tsx');

  const withSrc = renderToStaticMarkup(
    createElement(SafeImg, {
      src: '/m/img/test',
      alt: 'Cover',
      className: 'demo-img',
      loading: 'lazy',
      decoding: 'async',
      draggable: false,
      width: 64,
      height: 64,
      fallback: createElement('span', { className: 'demo-fb' }, 'FB'),
    }),
  );
  assert.match(withSrc, /<img\b/);
  assert.match(withSrc, /src="\/m\/img\/test"/);
  assert.match(withSrc, /alt="Cover"/);
  assert.match(withSrc, /class="demo-img"/);
  assert.match(withSrc, /loading="lazy"/);
  assert.match(withSrc, /decoding="async"/);
  assert.match(withSrc, /draggable="false"/);
  assert.match(withSrc, /width="64"/);
  assert.match(withSrc, /height="64"/);
  assert.doesNotMatch(withSrc, /demo-fb/);

  const withNull = renderToStaticMarkup(
    createElement(SafeImg, {
      src: null,
      alt: '',
      fallback: createElement('span', { className: 'demo-fb' }, 'FB'),
    }),
  );
  assert.doesNotMatch(withNull, /<img\b/);
  assert.match(withNull, /demo-fb/);

  const withEmptyAndNoFallback = renderToStaticMarkup(createElement(SafeImg, { src: '', alt: '' }));
  assert.equal(withEmptyAndNoFallback, '');
});

test('SafeImg switches to fallback on error, recovers on src change, and resets on load', async () => {
  const statefulVite = await createUiVite([
    {
      name: 'hook-safe-img-state',
      enforce: 'pre',
      transform(code, id) {
        if (!id.endsWith('/src/ui/SafeImg.tsx')) return null;
        return code.replace("from 'react'", "from 'virtual:safe-img-react'");
      },
      resolveId(source) {
        if (source === 'virtual:safe-img-react') return '\0virtual:safe-img-react';
        return null;
      },
      load(id) {
        if (id === '\0virtual:safe-img-react') {
          return `export function useState(initial) {
            const box = globalThis.__safeImgStateBox;
            if (!box.ready) {
              box.value = initial;
              box.ready = true;
            }
            return [box.value, (next) => { box.value = typeof next === 'function' ? next(box.value) : next; }];
          }
          export function useEffect() {}`;
        }
        return null;
      },
    },
  ]);

  try {
    globalThis.__safeImgStateBox = { ready: false, value: null };
    const { SafeImg } = await statefulVite.ssrLoadModule('/src/ui/SafeImg.tsx');
    const fallback = createElement('span', { className: 'fb' }, 'fallback');
    let errorCalls = 0;
    let loadCalls = 0;

    const first = SafeImg({
      src: 'https://bad.example/cover1.jpg',
      alt: '',
      fallback,
      onError: () => {
        errorCalls += 1;
      },
      onLoad: () => {
        loadCalls += 1;
      },
    });
    assert.equal(first.type, 'img');
    assert.equal(first.props.src, 'https://bad.example/cover1.jpg');

    first.props.onError({ type: 'error' });
    assert.equal(errorCalls, 1);

    const afterError = SafeImg({
      src: 'https://bad.example/cover1.jpg',
      alt: '',
      fallback,
    });
    assert.equal(afterError.props.children, fallback);

    const recovered = SafeImg({
      src: 'https://good.example/cover2.jpg',
      alt: '',
      fallback,
      onLoad: () => {
        loadCalls += 1;
      },
    });
    assert.equal(recovered.type, 'img');
    assert.equal(recovered.props.src, 'https://good.example/cover2.jpg');

    recovered.props.onLoad({ type: 'load' });
    assert.equal(loadCalls, 1);

    const retriedOld = SafeImg({
      src: 'https://bad.example/cover1.jpg',
      alt: '',
      fallback,
    });
    assert.equal(retriedOld.type, 'img');
    assert.equal(retriedOld.props.src, 'https://bad.example/cover1.jpg');
  } finally {
    delete globalThis.__safeImgStateBox;
    await statefulVite.close();
  }
});

test('SafeImg switches to fallbackSrc when the primary source fails', async () => {
  const statefulVite = await createUiVite([
    {
      name: 'hook-safe-img-fallback-state',
      enforce: 'pre',
      transform(code, id) {
        if (!id.endsWith('/src/ui/SafeImg.tsx')) return null;
        return code.replace("from 'react'", "from 'virtual:safe-img-fallback-react'");
      },
      resolveId(source) {
        if (source === 'virtual:safe-img-fallback-react')
          return '\0virtual:safe-img-fallback-react';
        return null;
      },
      load(id) {
        if (id === '\0virtual:safe-img-fallback-react') {
          return `export function useState(initial) {
            const box = globalThis.__safeImgFallbackStateBox;
            if (!box.ready) {
              box.value = initial;
              box.ready = true;
            }
            return [box.value, (next) => { box.value = typeof next === 'function' ? next(box.value) : next; }];
          }
          export function useEffect() {}`;
        }
        return null;
      },
    },
  ]);

  try {
    globalThis.__safeImgFallbackStateBox = { ready: false, value: null };
    const { SafeImg } = await statefulVite.ssrLoadModule('/src/ui/SafeImg.tsx');
    const fallback = createElement('span', { className: 'fb' }, 'fallback');

    const first = SafeImg({
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(first.type, 'img');
    assert.equal(first.props.src, '/m/img/primary');

    first.props.onError({ type: 'error' });
    const second = SafeImg({
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(second.type, 'img');
    assert.equal(second.props.src, '/m/img/secondary');

    second.props.onError({ type: 'error' });
    const broken = SafeImg({
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(broken.props.children, fallback);
  } finally {
    delete globalThis.__safeImgFallbackStateBox;
    await statefulVite.close();
  }
});

function safeImgHookPlugin(name) {
  const virtual = `virtual:${name}-react`;
  return {
    name,
    enforce: 'pre',
    transform(code, id) {
      if (!id.endsWith('/src/ui/SafeImg.tsx')) return null;
      return code.replace("from 'react'", `from '${virtual}'`);
    },
    resolveId(source) {
      if (source === virtual) return `\0${virtual}`;
      return null;
    },
    load(id) {
      if (id !== `\0${virtual}`) return null;
      return `function runtime() { return globalThis.__safeImgHookRuntime; }
        export function useState(initial) {
          const rt = runtime();
          const at = rt.index++;
          if (rt.hooks.length <= at) {
            rt.hooks[at] = {
              state: typeof initial === 'function' ? initial() : initial,
              deps: undefined,
              cleanup: null,
            };
          }
          const hook = rt.hooks[at];
          return [hook.state, (next) => {
            hook.state = typeof next === 'function' ? next(hook.state) : next;
          }];
        }
        export function useEffect(effect, deps) {
          const rt = runtime();
          const at = rt.index++;
          if (rt.hooks.length <= at) rt.hooks[at] = { deps: undefined, cleanup: null };
          const hook = rt.hooks[at];
          const changed = !deps || !hook.deps || deps.length !== hook.deps.length ||
            deps.some((value, index) => !Object.is(value, hook.deps[index]));
          if (changed) {
            hook.deps = deps;
            rt.pending.push({ hook, effect });
          }
        }`;
    },
  };
}

function installSafeImgHookRuntime() {
  const timers = new Map();
  let nextTimer = 1;
  const realSetTimeout = globalThis.setTimeout;
  const realClearTimeout = globalThis.clearTimeout;
  globalThis.setTimeout = (fn, delay) => {
    const id = nextTimer++;
    timers.set(id, { delay, fn });
    return id;
  };
  globalThis.clearTimeout = (id) => {
    timers.delete(id);
  };
  const rt = {
    hooks: [],
    index: 0,
    pending: [],
    delays() {
      return [...timers.values()].map((timer) => timer.delay);
    },
    fireNextTimer() {
      const next = timers.entries().next().value;
      assert.ok(next, 'expected a pending timer');
      timers.delete(next[0]);
      next[1].fn();
    },
    render(SafeImg, props) {
      rt.index = 0;
      rt.pending = [];
      const out = SafeImg(props);
      for (const item of rt.pending) {
        if (typeof item.hook.cleanup === 'function') item.hook.cleanup();
        const cleanup = item.effect();
        item.hook.cleanup = typeof cleanup === 'function' ? cleanup : null;
      }
      rt.pending = [];
      return out;
    },
    unmount() {
      for (const hook of rt.hooks) {
        if (typeof hook.cleanup === 'function') hook.cleanup();
        hook.cleanup = null;
      }
    },
    restore() {
      rt.unmount();
      globalThis.setTimeout = realSetTimeout;
      globalThis.clearTimeout = realClearTimeout;
    },
  };
  globalThis.__safeImgHookRuntime = rt;
  return rt;
}

test('SafeImg retries a broken source with backoff and settles on fallback after all attempts', async () => {
  const retryVite = await createUiVite([safeImgHookPlugin('hook-safe-img-retry')]);
  let runtime;
  try {
    const { SafeImg } = await retryVite.ssrLoadModule('/src/ui/SafeImg.tsx');
    runtime = installSafeImgHookRuntime();
    const fallback = createElement('span', { className: 'fb' }, 'fallback');
    const src = 'https://bad.example/retry.jpg';
    let errorCalls = 0;
    const props = {
      src,
      alt: '',
      fallback,
      onError: () => {
        errorCalls += 1;
      },
    };

    let out = runtime.render(SafeImg, props);
    assert.equal(out.type, 'img');
    assert.deepEqual(runtime.delays(), []);

    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, props);
    assert.equal(out.props.children, fallback);
    assert.equal(errorCalls, 1);
    assert.deepEqual(runtime.delays(), [400]);

    for (const [index, delay] of [1200, 2500].entries()) {
      runtime.fireNextTimer();
      out = runtime.render(SafeImg, props);
      assert.equal(out.type, 'img');
      assert.equal(out.props.src, src);
      assert.deepEqual(runtime.delays(), []);
      out.props.onError({ type: 'error' });
      out = runtime.render(SafeImg, props);
      assert.equal(out.props.children, fallback);
      assert.deepEqual(runtime.delays(), [delay]);
      assert.equal(errorCalls, index + 2);
    }

    runtime.fireNextTimer();
    out = runtime.render(SafeImg, props);
    assert.equal(out.type, 'img');
    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, props);
    assert.equal(out.props.children, fallback);
    assert.deepEqual(runtime.delays(), []);
    assert.equal(errorCalls, 4);

    out = runtime.render(SafeImg, props);
    assert.equal(out.props.children, fallback, 'exhausted retries stay on fallback');
  } finally {
    runtime?.restore();
    delete globalThis.__safeImgHookRuntime;
    await retryVite.close();
  }
});

test('SafeImg clears pending retry timers when src changes or the component unmounts', async () => {
  const retryVite = await createUiVite([safeImgHookPlugin('hook-safe-img-retry-cleanup')]);
  let runtime;
  try {
    const { SafeImg } = await retryVite.ssrLoadModule('/src/ui/SafeImg.tsx');
    runtime = installSafeImgHookRuntime();
    const fallback = createElement('span', { className: 'fb' }, 'fallback');
    const base = { alt: '', fallback };

    let out = runtime.render(SafeImg, { ...base, src: 'https://bad.example/one.jpg' });
    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, { ...base, src: 'https://bad.example/one.jpg' });
    assert.equal(out.props.children, fallback);
    assert.deepEqual(runtime.delays(), [400]);

    out = runtime.render(SafeImg, { ...base, src: 'https://good.example/two.jpg' });
    assert.equal(out.type, 'img');
    assert.equal(out.props.src, 'https://good.example/two.jpg');
    assert.deepEqual(runtime.delays(), [], 'src change cancels the old retry timer');

    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, { ...base, src: 'https://good.example/two.jpg' });
    assert.equal(out.props.children, fallback);
    assert.deepEqual(runtime.delays(), [400]);
    runtime.unmount();
    assert.deepEqual(runtime.delays(), [], 'unmount cancels the pending retry timer');
  } finally {
    runtime?.restore();
    delete globalThis.__safeImgHookRuntime;
    await retryVite.close();
  }
});

test('SafeImg uses implicit x-target mirror fallback and retries explicit fallbackSrc', async () => {
  const retryVite = await createUiVite([safeImgHookPlugin('hook-safe-img-fallbacks')]);
  let runtime;
  try {
    const { SafeImg } = await retryVite.ssrLoadModule('/src/ui/SafeImg.tsx');
    const media = await retryVite.ssrLoadModule('/src/ui/media.ts');
    runtime = installSafeImgHookRuntime();
    const fallback = createElement('span', { className: 'fb' }, 'fallback');

    const proxied = `${media.IMAGE_UPSTREAM}/x-target/YXJ0`;
    const expectedMirror = `${media.IMAGE_FALLBACK_UPSTREAM}/x-target/YXJ0`;
    let out = runtime.render(SafeImg, { src: proxied, alt: '', fallback });
    assert.equal(out.props.src, proxied);
    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, { src: proxied, alt: '', fallback });
    assert.equal(out.type, 'img');
    assert.equal(out.props.src, expectedMirror);
    assert.deepEqual(runtime.delays(), []);

    out = runtime.render(SafeImg, {
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(out.props.src, '/m/img/primary');
    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, {
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(out.type, 'img');
    assert.equal(out.props.src, '/m/img/secondary');
    assert.deepEqual(runtime.delays(), []);

    out.props.onError({ type: 'error' });
    out = runtime.render(SafeImg, {
      src: '/m/img/primary',
      fallbackSrc: '/m/img/secondary',
      alt: '',
      fallback,
    });
    assert.equal(out.props.children, fallback);
    assert.deepEqual(runtime.delays(), [400]);
  } finally {
    runtime?.restore();
    delete globalThis.__safeImgHookRuntime;
    await retryVite.close();
  }
});

test('mobile imageProxyUrl uses the direct mirror x-target path', async () => {
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  const { imageProxyUrl } = await vite.ssrLoadModule('/src/ui/media.ts');
  mobile.setMobileUi(true);
  try {
    const raw = 'https://i1.sndcdn.com/artworks-abc-t500x500.jpg';
    const url = imageProxyUrl(raw, 't300x300');
    assert.equal(
      url,
      `https://images.scnative.dev/x-target/${encodeURIComponent(btoa('https://i1.sndcdn.com/artworks-abc-t300x300.jpg'))}`,
    );
    const alt = imageProxyUrl(raw, 't200x200', 'https://images.scnative.space');
    assert.equal(
      alt,
      `https://images.scnative.space/x-target/${encodeURIComponent(btoa('https://i1.sndcdn.com/artworks-abc-t200x200.jpg'))}`,
    );
    const avatar = imageProxyUrl(
      'https://storage.scnative.dev/user-media/avatars/1/avatar.jpg',
      't200x200',
    );
    assert.ok(avatar?.startsWith('/m/img/'));
    const relay = imageProxyUrl(
      'https://storage.r1.relay.scnative.dev/user-media/avatars/1/avatar.jpg',
      't200x200',
    );
    assert.ok(relay?.startsWith('/m/img/'));
  } finally {
    mobile.setMobileUi(false);
  }
});

test('Card, TrackRow, and Avatar render SafeImg and fallback artwork cleanly', async () => {
  const { Card } = await vite.ssrLoadModule('/src/ui/Card.tsx');
  const { TrackRow } = await vite.ssrLoadModule('/src/ui/TrackRow.tsx');
  const { Avatar } = await vite.ssrLoadModule('/src/ui/Avatar.tsx');

  const cardWithCover = renderToStaticMarkup(
    createElement(Card, { cover: '/m/img/card', title: 'Track A' }),
  );
  assert.match(cardWithCover, /<img[^>]+class="ui-card__img"/);

  const cardWithoutCover = renderToStaticMarkup(
    createElement(Card, { cover: null, title: 'Track B' }),
  );
  assert.doesNotMatch(cardWithoutCover, /<img\b/);
  assert.match(cardWithoutCover, /ui-card__fallback/);

  const rowWithoutCover = renderToStaticMarkup(
    createElement(TrackRow, { cover: null, title: 'Row A', onPlay: () => {} }),
  );
  assert.doesNotMatch(rowWithoutCover, /<img\b/);
  assert.match(rowWithoutCover, /ui-trow__fallback/);

  const avatarWithoutSrc = renderToStaticMarkup(
    createElement(Avatar, { src: null, alt: 'Daft Punk' }),
  );
  assert.doesNotMatch(avatarWithoutSrc, /<img\b/);
  assert.match(avatarWithoutSrc, /ui-avatar__fallback[^>]*>DP</);
});

test('DiscordCard proxies external Discord avatar URLs through /m/img/', async () => {
  const { imageProxyUrl } = await vite.ssrLoadModule('/src/ui/media.ts');
  const raw = 'https://cdn.discordapp.com/avatars/123456/abcdef.webp?size=128';
  const proxied = imageProxyUrl(raw);
  assert.ok(proxied?.startsWith('/m/img/'));
  const decoded = JSON.parse(atob(decodeURIComponent(proxied.slice('/m/img/'.length))));
  assert.equal(decoded[0], raw);
  assert.equal(decoded[1], 'https://images.scnative.dev');
  assert.equal(decoded[2], 'https://images.scnative.space');

  const sizedRaw = 'https://i1.sndcdn.com/artworks-abc-t500x500.jpg';
  const down = imageProxyUrl(sizedRaw, 't300x300');
  const decodedDown = JSON.parse(atob(decodeURIComponent(down.slice('/m/img/'.length))));
  assert.equal(decodedDown[0], 'https://i1.sndcdn.com/artworks-abc-t300x300.jpg');

  const source = readFileSync(uiPath('src/star/ManageCards.tsx'), 'utf8');
  assert.match(source, /src=\{imageProxyUrl\(discord\?\.avatar_url\)\}/);
});

test('no raw img tags remain outside ui/src/chat and SafeImg', () => {
  const srcRoot = uiPath('src');
  const files = collectSourceFiles(srcRoot);
  const offenders = [];
  for (const file of files) {
    const rel = relative(srcRoot, file).split(pathSep).join('/');
    if (rel.startsWith('chat/') || rel === 'ui/SafeImg.tsx') continue;
    const text = readFileSync(file, 'utf8');
    if (/<img\b/.test(text)) offenders.push(rel);
  }
  assert.deepEqual(offenders, []);
});
