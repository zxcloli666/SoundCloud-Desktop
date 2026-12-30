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

test('queue targets skip the current and played tracks and indicate direction', async () => {
  const { resolveDropTarget, sortableTracks } = await vite.ssrLoadModule('/src/queue/QueueDrag.ts');
  const rows = [0, 1, 2, 3].map((index) => ({
    kind: 'track',
    index,
    sortable: index >= 2,
    group: 'context',
    height: 50,
    y: index * 50,
  }));
  assert.equal(resolveDropTarget(sortableTracks(rows.slice(0, 2)), 0, 2), null);
  assert.deepEqual(resolveDropTarget(sortableTracks(rows), 0, 3), {
    index: 2,
    group: 'context',
    indicatorY: 100,
  });
  assert.deepEqual(resolveDropTarget(sortableTracks(rows), 190, 2), {
    index: 3,
    group: 'context',
    indicatorY: 200,
  });
});

test('More shares active route matching for library sections, nested pages and query tabs', async () => {
  const { isRouteActive } = await vite.ssrLoadModule('/src/router/router.ts');
  assert.equal(isRouteActive('/library/likes', '?surface=main', '/library/likes', true), true);
  assert.equal(isRouteActive('/library/likes', '', '/library/superlikes', true), false);
  assert.equal(isRouteActive('/offline/local', '', '/offline'), true);
  assert.equal(isRouteActive('/star', '?surface=main&tab=style', '/star?tab=style'), true);
  assert.equal(isRouteActive('/star', '?tab=other', '/star?tab=style'), false);
});
