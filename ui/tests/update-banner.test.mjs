import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { uiPath } from './harness.mjs';

test('UpdateBanner uses a stacked two-row card layout so title and actions never squeeze each other', () => {
  const css = readFileSync(uiPath('src/update/UpdateBanner.css'), 'utf8');
  const root = css.match(/\.up-banner\s*\{([^}]*)\}/);
  assert.ok(root, 'expected .up-banner rule');
  assert.match(root[1], /flex-direction:\s*column/);

  const acts = css.match(/\.up-banner__acts\s*\{([^}]*)\}/);
  assert.ok(acts, 'expected .up-banner__acts rule');
  assert.match(acts[1], /flex-wrap:\s*wrap/);

  const tsx = readFileSync(uiPath('src/update/UpdateBanner.tsx'), 'utf8');
  assert.match(tsx, /up-banner__head/);
  assert.match(tsx, /up-banner__ver/);
  assert.match(tsx, /isRedundantTitle/);
});
