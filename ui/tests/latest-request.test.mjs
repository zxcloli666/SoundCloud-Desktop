import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('late chat replies are ignored after retry, closing and reopening the same conversation', async () => {
  const vite = await createUiVite();
  try {
    const { latestRequest } = await vite.ssrLoadModule('/src/core/latestRequest.ts');
    const request = latestRequest();
    const first = request.start();
    const retry = request.start();
    assert.equal(first(), false);
    assert.equal(retry(), true);
    request.invalidate();
    assert.equal(retry(), false);
    const reopened = request.start();
    assert.equal(retry(), false);
    assert.equal(reopened(), true);
  } finally {
    await vite.close();
  }
});
