import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('all 11 star core locales define fallback provider keys with zero em or en dashes', async () => {
  const dir = uiPath('src/i18n/locales/star/core');
  const files = readdirSync(dir)
    .filter((name) => name.endsWith('.ts'))
    .sort();
  assert.equal(files.length, 11);

  for (const file of files) {
    const code = file.replace(/\.ts$/, '');
    const cap = code[0].toUpperCase() + code.slice(1);
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/star/core/${file}`);
    const obj = mod[`starCore${cap}`];
    assert.ok(obj, `missing export starCore${cap}`);
    for (const key of ['spFallbackProvider', 'spFallbackSwitching']) {
      const value = obj[key];
      assert.equal(typeof value, 'string', `${file}:${key} must be string`);
      assert.ok(value.trim().length > 0, `empty value in ${file}:${key}`);
      assert.ok(
        !value.includes('\u2014') && !value.includes('\u2013'),
        `dash found in ${file}:${key}`,
      );
    }
  }
});

test('PayStage wires pay.fallback RPC gated strictly on fallback_available', () => {
  const payStageSrc = readFileSync(uiPath('src/star/PayStage.tsx'), 'utf8');
  assert.ok(payStageSrc.includes("rpc('pay.fallback')"));
  assert.ok(payStageSrc.includes('view?.fallback_available'));
  assert.ok(payStageSrc.includes('view?.fallback_loading'));
  assert.ok(payStageSrc.includes('act="pay-fallback"'));
  assert.ok(
    payStageSrc.includes("t(fallback.busy ? 'spFallbackSwitching' : 'spFallbackProvider')"),
  );

  const shopModalSrc = readFileSync(uiPath('src/star/tags-shop/ShopCheckoutModal.tsx'), 'utf8');
  assert.ok(shopModalSrc.includes('<PayStageBody />'));
});
