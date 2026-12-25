import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createUiVite } from './harness.mjs';

let vite;
before(async () => {
  vite = await createUiVite();
});
after(async () => {
  await vite.close();
});

test('deck title accepts drops only from its own board and ignores a self-drop', async () => {
  const { hitTestZone } = await vite.ssrLoadModule('/src/player/PlayerZones.tsx');
  const zone = { getAttribute: (key) => ({ 'data-zone': 'title', 'data-surface': 'deck' })[key] };
  const target = {
    closest: (selector) =>
      selector === '[data-zone-item]' ? { getAttribute: () => 'like' } : zone,
  };
  assert.deepEqual(hitTestZone(target, 'deck', 'next'), { zone: 'title', before: 'like' });
  assert.equal(hitTestZone(target, 'deck', 'like'), null);
  assert.equal(hitTestZone(target, 'player', 'next'), null);
  assert.equal(hitTestZone(null, 'deck', 'next'), null);
});

test('pointer reorder commits once, ignores taps and other pointers, and cancels stale gestures', async (t) => {
  const { beginReorder } = await vite.ssrLoadModule('/src/ui/usePointerReorder.ts');
  const win = new EventTarget();
  win.setTimeout = setTimeout;
  const previous = globalThis.window;
  globalThis.window = win;
  t.after(() => {
    if (previous === undefined) delete globalThis.window;
    else globalThis.window = previous;
  });
  const events = [];
  const start = () =>
    beginReorder(
      { pointerId: 7, clientX: 10, clientY: 20 },
      {
        over: (e) => events.push(e.clientY),
        end: (e) => events.push(e ? 'move' : 'cancel'),
      },
    );
  const pointer = (type, y, pointerId = 7) =>
    win.dispatchEvent(Object.assign(new Event(type), { pointerId, clientX: 10, clientY: y }));
  start();
  pointer('pointermove', 23);
  pointer('pointerup', 23);
  assert.deepEqual(events, []);
  start();
  pointer('pointermove', 90, 8);
  pointer('pointermove', 90);
  pointer('pointerup', 90, 8);
  pointer('pointerup', 90);
  pointer('pointerup', 90);
  const close = start();
  pointer('pointermove', 100);
  close();
  pointer('pointerup', 100);
  start();
  pointer('pointermove', 110);
  win.dispatchEvent(new Event('blur'));
  pointer('pointerup', 110);
  assert.deepEqual(events, [90, 'move', 100, 'cancel', 110, 'cancel']);
});
