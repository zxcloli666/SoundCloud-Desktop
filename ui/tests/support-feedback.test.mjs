import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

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
