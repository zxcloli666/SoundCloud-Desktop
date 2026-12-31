import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('virtual windows cover partial rows and recover from stale offsets after filtering', async (t) => {
  const vite = await createUiVite();
  t.after(() => vite.close());
  const { sliceRange } = await vite.ssrLoadModule('/src/ui/sliceRange.ts');
  assert.deepEqual(sliceRange(1, 200, 30, 50, 0), { start: 0, end: 5 });
  assert.deepEqual(sliceRange(32000, 200, 3, 50, 1), { start: 0, end: 3 });
  assert.deepEqual(sliceRange(32000, 200, 9, 50, 1), { start: 4, end: 9 });
  assert.deepEqual(sliceRange(0, 200, 0, 50, 1), { start: 0, end: 0 });
});
