import assert from 'node:assert/strict';
import test from 'node:test';
import { createElement } from 'react';
import { renderToString } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

function Probe({ useSeekController, sent, capture }) {
  const value = useSeekController({
    liveClock: false,
    durationSec: 100,
    disabled: false,
    clock: { pos: 10, playing: false, at: 1 },
    onSeek: (pos) => sent.push(pos),
  });
  capture(value);
  return null;
}

test('seek input ordering', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const { useSeekController } = await vite.ssrLoadModule('/src/ui/useSeek.ts');
  function fixture() {
    const sent = [];
    const released = [];
    let captured = null;
    let controller;
    renderToString(
      createElement(Probe, {
        useSeekController,
        sent,
        capture: (value) => {
          controller = value;
        },
      }),
    );
    const { refs, handlers } = controller;
    refs.current.track = {
      getBoundingClientRect: () => ({ left: 0, width: 100 }),
      setPointerCapture(id) {
        captured = id;
      },
      hasPointerCapture: (id) => captured === id,
      releasePointerCapture(id) {
        if (captured === id) captured = null;
        released.push(id);
      },
      setAttribute() {},
    };
    return { sent, released, ...handlers, onWheel: controller.onWheel };
  }
  const pointer = { button: 0, pointerId: 1, clientX: 35, preventDefault() {} };
  const wheel = { deltaY: -1, preventDefault() {} };
  await t.test('coalesces hover measurements and discards a pending move on release', () => {
    const oldRequest = globalThis.requestAnimationFrame;
    const oldCancel = globalThis.cancelAnimationFrame;
    let pending;
    let frames = 0;
    globalThis.requestAnimationFrame = (fn) => {
      pending = fn;
      return ++frames;
    };
    globalThis.cancelAnimationFrame = () => {
      pending = undefined;
    };
    try {
      const f = fixture();
      f.onPointerDown(pointer);
      for (let x = 1; x <= 80; x++) f.onPointerMove({ ...pointer, clientX: x });
      assert.equal(frames, 1);
      pending();
      f.onPointerMove(pointer);
      f.onPointerUp({ ...pointer, clientX: 92 });
      assert.equal(pending, undefined);
      assert.deepEqual(f.sent, [92]);
      assert.deepEqual(f.released, [1]);
    } finally {
      globalThis.requestAnimationFrame = oldRequest;
      globalThis.cancelAnimationFrame = oldCancel;
    }
  });
  await t.test('cancellation never seeks and releases pointer capture', () => {
    const f = fixture();
    f.onPointerDown(pointer);
    f.onPointerCancel(pointer);
    assert.deepEqual(f.sent, []);
    assert.deepEqual(f.released, [1]);
  });
  await t.test('release wins over queued wheel and uses final coordinate', (ctx) => {
    ctx.mock.timers.enable({ apis: ['setTimeout'] });
    const f = fixture();
    f.onWheel(wheel);
    f.onPointerDown(pointer);
    f.onPointerUp({ ...pointer, clientX: 75 });
    ctx.mock.timers.tick(250);
    assert.deepEqual(f.sent, [75]);
  });
  await t.test('diagonal scroll prefers vertical direction', (ctx) => {
    ctx.mock.timers.enable({ apis: ['setTimeout'] });
    const f = fixture();
    f.onWheel({ ...wheel, deltaY: 3, deltaX: 1 });
    ctx.mock.timers.tick(250);
    assert.deepEqual(f.sent, [5]);
  });
  await t.test('rapid keys accumulate before the clock replies', () => {
    const f = fixture();
    const key = { key: 'ArrowRight', preventDefault() {}, stopPropagation() {} };
    f.onKeyDown(key);
    f.onKeyDown(key);
    assert.deepEqual(f.sent, [15, 20]);
  });
});
