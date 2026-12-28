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

test('resolveListDropTarget computes target index and indicator position', async () => {
  const { resolveListDropTarget } = await vite.ssrLoadModule('/src/ui/useListReorder.ts');

  assert.equal(resolveListDropTarget(20, 0, 64, 2, 0), null);
  assert.equal(resolveListDropTarget(20, 1, 64, 2, 0), null);

  assert.deepEqual(resolveListDropTarget(-30, 5, 64, 2, 2), { index: 0, indicatorY: 0 });
  assert.deepEqual(resolveListDropTarget(70, 5, 64, 2, 3), { index: 1, indicatorY: 65 });
  assert.deepEqual(resolveListDropTarget(200, 5, 64, 2, 0), { index: 3, indicatorY: 263 });
  assert.deepEqual(resolveListDropTarget(999, 5, 64, 2, 0), { index: 4, indicatorY: 329 });
});

test('PlayerZones readZone supports title zone and ignores slider/no-drag targets', async () => {
  const { readZone, shouldIgnoreZoneDragTarget } = await vite.ssrLoadModule(
    '/src/player/PlayerZones.tsx',
  );

  const makeEl = (attrs = {}, parent = null) => ({
    parentElement: parent,
    getAttribute(name) {
      return Object.hasOwn(attrs, name) ? attrs[name] : null;
    },
    closest(selector) {
      const parts = selector.split(',').map((s) => s.trim());
      let cur = this;
      while (cur) {
        for (const part of parts) {
          if (part === '[data-no-drag]' && cur.getAttribute('data-no-drag') !== null) return cur;
          if (part === '[role="slider"]' && cur.getAttribute('role') === 'slider') return cur;
        }
        cur = cur.parentElement;
      }
      return null;
    },
  });

  assert.equal(readZone(makeEl({ 'data-zone': 'title' })), 'title');
  assert.equal(readZone(makeEl({ 'data-zone': 'left' })), 'left');
  assert.equal(readZone(makeEl({ 'data-zone': 'before' })), 'before');
  assert.equal(readZone(makeEl({ 'data-zone': 'after' })), 'after');
  assert.equal(readZone(makeEl({ 'data-zone': 'right' })), 'right');
  assert.equal(readZone(makeEl({ 'data-zone': 'other' })), null);

  const prevElement = globalThis.Element;
  const prevNode = globalThis.Node;
  class FakeNode {}
  class FakeElement extends FakeNode {
    constructor(attrs = {}, parent = null) {
      super();
      this.attrs = attrs;
      this.parentElement = parent;
    }
    getAttribute(name) {
      return Object.hasOwn(this.attrs, name) ? this.attrs[name] : null;
    }
    closest(selector) {
      const parts = selector.split(',').map((s) => s.trim());
      let cur = this;
      while (cur) {
        for (const part of parts) {
          if (part === '[data-no-drag]' && cur.getAttribute('data-no-drag') !== null) return cur;
          if (part === '[role="slider"]' && cur.getAttribute('role') === 'slider') return cur;
        }
        cur = cur.parentElement;
      }
      return null;
    }
  }
  globalThis.Node = FakeNode;
  globalThis.Element = FakeElement;

  try {
    const noDragWrap = new FakeElement({ 'data-no-drag': '' });
    const slider = new FakeElement({ role: 'slider' }, noDragWrap);
    const thumb = new FakeElement({}, slider);
    const muteBtn = new FakeElement({});

    assert.equal(shouldIgnoreZoneDragTarget(thumb), true);
    assert.equal(shouldIgnoreZoneDragTarget(muteBtn), false);
    assert.equal(shouldIgnoreZoneDragTarget(null), true);
  } finally {
    globalThis.Element = prevElement;
    globalThis.Node = prevNode;
  }
});
