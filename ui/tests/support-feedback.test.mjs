import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('tag lookup delivers every unique user across the RPC batch limit', async () => {
  const vite = await createUiVite();
  try {
    const { tagBatch } = await vite.ssrLoadModule('/src/tags/tagBatch.ts');
    const batches = [];
    const flushed = Promise.withResolvers();
    const enqueue = tagBatch((ids) => {
      batches.push(ids);
      flushed.resolve();
    });
    const ids = Array.from({ length: 205 }, (_, i) => String(i));
    for (const id of [...ids, ...ids]) enqueue(id);
    await flushed.promise;
    assert.deepEqual(
      batches.map((batch) => batch.length),
      [100, 100, 5],
    );
    assert.deepEqual(batches.flat(), ids);
  } finally {
    await vite.close();
  }
});

test('playback rate accepts hundredths on both sides of normal speed', async () => {
  const vite = await createUiVite();
  try {
    const { snapValue } = await vite.ssrLoadModule('/src/ui/Slider.tsx');
    for (const rate of [0.5, 0.99, 1, 1.01, 1.23, 2]) {
      assert.equal(snapValue(rate, 0.5, 2, 0.01, [1], 0.005, false), rate);
    }
  } finally {
    await vite.close();
  }
});
