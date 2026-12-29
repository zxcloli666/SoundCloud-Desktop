import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

const ANDROID_UA =
  'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/128.0.0.0 Mobile Safari/537.36';
const LINUX_UA =
  'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36';
const MAC_UA =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('android user agent detection matches webview and ignores desktops', async () => {
  const { isAndroidUa } = await vite.ssrLoadModule('/src/core/platform.ts');
  assert.equal(isAndroidUa(ANDROID_UA), true);
  assert.equal(isAndroidUa(LINUX_UA), false);
  assert.equal(isAndroidUa(MAC_UA), false);
  assert.equal(isAndroidUa(''), false);
});

test('android platform forces mobile mode regardless of the stored flag', async () => {
  const platform = await vite.ssrLoadModule('/src/core/platform.ts');
  const mobile = await vite.ssrLoadModule('/src/core/mobile.ts');
  mobile.setMobileUi(false);
  try {
    assert.equal(mobile.isMobileUi(), false);
    assert.equal('mobile' in globalThis.document.documentElement.dataset, false);
    platform.setPlatformAndroid(true);
    assert.equal(platform.isAndroidPlatform(), true);
    assert.equal(mobile.isMobileUi(), true);
    assert.equal(globalThis.document.documentElement.dataset.mobile, '');
    mobile.setMobileUi(false);
    assert.equal(mobile.isMobileUi(), true);
    assert.equal(globalThis.document.documentElement.dataset.mobile, '');
  } finally {
    platform.setPlatformAndroid(false);
  }
  assert.equal(mobile.isMobileUi(), false);
  assert.equal('mobile' in globalThis.document.documentElement.dataset, false);
});

test('desktop only settings cards disappear on android', async () => {
  const platform = await vite.ssrLoadModule('/src/core/platform.ts');
  const { DesktopOnly } = await vite.ssrLoadModule('/src/settings/DesktopOnly.tsx');
  const element = createElement(DesktopOnly, null, createElement('span', null, 'desktop-card'));
  assert.match(renderToStaticMarkup(element), /desktop-card/);
  platform.setPlatformAndroid(true);
  try {
    assert.equal(renderToStaticMarkup(element), '');
  } finally {
    platform.setPlatformAndroid(false);
  }
});

test('back bridge calls the topmost handler and reports handled', async () => {
  const { pushBackHandler } = await vite.ssrLoadModule('/src/core/backHandler.ts');
  const calls = [];
  const offFirst = pushBackHandler(() => {
    calls.push('first');
    return false;
  });
  const offSecond = pushBackHandler(() => {
    calls.push('second');
    return true;
  });
  assert.equal(typeof globalThis.window.__scdBack, 'function');
  assert.equal(globalThis.window.__scdBack(), true);
  assert.deepEqual(calls, ['second']);

  offSecond();
  calls.length = 0;
  assert.equal(globalThis.window.__scdBack(), false);
  assert.deepEqual(calls, ['first']);

  offFirst();
  assert.equal(globalThis.window.__scdBack(), false);
});
