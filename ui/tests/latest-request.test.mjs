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

test('automatic and manual polls share one slot, late completion cannot reopen checkout', async () => {
  const vite = await createUiVite();
  try {
    const { checkoutSession } = await vite.ssrLoadModule('/src/star/tags-shop/checkoutSession.ts');
    const a = checkoutSession();
    const unmount = a.open();
    assert.equal(a.begin(), true);
    assert.equal(a.begin(), false);
    a.finish();
    assert.equal(a.begin(), true);
    unmount();
    const b = checkoutSession();
    b.open();
    a.finish();
    assert.equal(a.active(), false);
    assert.equal(a.begin(), false);
    assert.equal(b.begin(), true);
    b.close();
    b.finish();
    assert.equal(b.active(), false);
  } finally {
    await vite.close();
  }
});
