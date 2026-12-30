import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createUiVite } from './harness.mjs';

test('scroll bursts share geometry and unmount cancels pending work', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const { observeScroll } = await vite.ssrLoadModule('/src/core/scrollFrame.ts');
  let pending;
  let reads = 0;
  let frames = 0;
  const oldRaf = globalThis.requestAnimationFrame;
  const oldCancel = globalThis.cancelAnimationFrame;
  t.after(() => {
    globalThis.requestAnimationFrame = oldRaf;
    globalThis.cancelAnimationFrame = oldCancel;
  });
  globalThis.requestAnimationFrame = (fn) => {
    pending = fn;
    return ++frames;
  };
  globalThis.cancelAnimationFrame = () => {
    pending = undefined;
  };
  const el = Object.defineProperties(new EventTarget(), {
    scrollTop: {
      get: () => {
        reads++;
        return 100;
      },
    },
    scrollHeight: { value: 700 },
    clientHeight: { value: 400 },
  });
  const calls = [];
  const first = observeScroll(el, (v) => calls.push(v));
  const second = observeScroll(el, (v) => calls.push(v));
  for (let i = 0; i < 100; i++) el.dispatchEvent(new Event('scroll'));
  assert.equal(reads, 0);
  assert.equal(frames, 1);
  pending();
  assert.equal(reads, 1);
  assert.equal(calls.length, 2);
  assert.equal(calls[0], calls[1]);
  assert.equal(calls[0].remaining, 200);
  first();
  el.dispatchEvent(new Event('scroll'));
  second();
  assert.equal(pending, undefined);
  el.dispatchEvent(new Event('scroll'));
  assert.equal(frames, 2);
});
