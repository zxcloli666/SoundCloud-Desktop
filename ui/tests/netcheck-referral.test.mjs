import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('safeReferralUrl allows only valid https URLs', async () => {
  const { safeReferralUrl } = await vite.ssrLoadModule('/src/net-check/ReferralBanner.tsx');

  assert.equal(safeReferralUrl('https://xxx.vpn/ref?a=1'), 'https://xxx.vpn/ref?a=1');
  assert.equal(safeReferralUrl(null), null);
  assert.equal(safeReferralUrl(''), null);
  assert.equal(safeReferralUrl('http://xxx.vpn'), null);
  assert.equal(safeReferralUrl('javascript:alert(1)'), null);
  assert.equal(safeReferralUrl('https://'), null);
});

test('ReferralBanner wires opener.open_url and renders inside NetCheckModal', () => {
  const bannerSrc = readFileSync(uiPath('src/net-check/ReferralBanner.tsx'), 'utf8');
  const modalSrc = readFileSync(uiPath('src/net-check/NetCheckModal.tsx'), 'utf8');
  const cssSrc = readFileSync(uiPath('src/net-check/NetCheckReferral.css'), 'utf8');

  assert.ok(bannerSrc.includes("useSlice('ui.netcheck'"));
  assert.ok(bannerSrc.includes('if (referrals.length === 0) return null'));
  assert.ok(bannerSrc.includes('data-ui="netcheck-referral"'));
  assert.ok(bannerSrc.includes("rpc('opener.open_url'"));
  assert.ok(!bannerSrc.includes('window.open'));
  assert.ok(modalSrc.includes('<ReferralBanner />'));

  for (const src of [bannerSrc, modalSrc, cssSrc]) {
    assert.ok(!src.includes('\u2014') && !src.includes('\u2013'));
  }
});
