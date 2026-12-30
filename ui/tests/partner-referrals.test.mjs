import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
});

after(async () => {
  await vite.close();
});

test('all 11 star partner locales share identical keys, placeholders, and zero em/en dashes', async () => {
  const dir = uiPath('src/i18n/locales/star/partner');
  const files = readdirSync(dir)
    .filter((name) => name.endsWith('.ts'))
    .sort();
  assert.equal(files.length, 11);

  const enMod = await vite.ssrLoadModule('/src/i18n/locales/star/partner/en.ts');
  const enObj = enMod.starPartnerEn;
  const enKeys = Object.keys(enObj).sort();
  const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  for (const file of files) {
    const code = file.replace(/\.ts$/, '');
    const cap = code[0].toUpperCase() + code.slice(1);
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/star/partner/${file}`);
    const obj = mod[`starPartner${cap}`];
    assert.ok(obj, `missing export starPartner${cap}`);
    assert.deepEqual(Object.keys(obj).sort(), enKeys, `key mismatch in ${file}`);
    for (const key of enKeys) {
      const value = obj[key];
      assert.equal(typeof value, 'string', `${file}:${key} must be string`);
      assert.ok(value.trim().length > 0, `empty value in ${file}:${key}`);
      assert.ok(
        !value.includes('\u2014') && !value.includes('\u2013'),
        `dash found in ${file}:${key}`,
      );
      assert.deepEqual(
        placeholders(value),
        placeholders(enObj[key]),
        `placeholder mismatch ${file}:${key}`,
      );
    }
  }
});

test('partner slug parsing, discount calculation, error mapping, and portal link', async () => {
  const { parsePartnerSlug, isPlainPartnerDraft, partnerErrorKey, computePartnerDiscount } =
    await vite.ssrLoadModule('/src/star/partner.ts');
  const { APP_LINKS } = await vite.ssrLoadModule('/src/core/links.ts');

  assert.equal(APP_LINKS.portal, 'https://portal.getsoundcloud.app');

  assert.equal(parsePartnerSlug('Vanya'), 'vanya');
  assert.equal(parsePartnerSlug('cool_dj-99'), 'cool_dj-99');
  assert.equal(parsePartnerSlug('ab'), null);
  assert.equal(parsePartnerSlug('STAR-ABCD-1234-EFGH-5678'), null);
  assert.equal(parsePartnerSlug('JOIN-AB12-CD34-EF56'), null);
  assert.equal(parsePartnerSlug('bad slug'), null);

  assert.equal(isPlainPartnerDraft('cool_dj'), true);
  assert.equal(isPlainPartnerDraft('my-promo'), true);
  assert.equal(isPlainPartnerDraft('STAR-ABCD'), false);
  assert.equal(isPlainPartnerDraft('JOIN-AB12'), false);
  assert.equal(isPlainPartnerDraft('vanya'), false);

  assert.equal(partnerErrorKey('partner_link_not_found'), 'spPartnerErrNotFound');
  assert.equal(partnerErrorKey('partner_self_ref'), 'spPartnerErrSelf');
  assert.equal(partnerErrorKey('partner_already_converted'), 'spPartnerErrUsed');
  assert.equal(partnerErrorKey('partner_ineligible_paid'), 'spPartnerErrIneligible');
  assert.equal(partnerErrorKey('network'), 'spPartnerErrGeneric');

  const plans = [
    {
      id: 'm1',
      months: 1,
      period_days: 30,
      savings_pct: 0,
      price: { RUB: 299, USD: 399, XTR: 199 },
    },
    {
      id: 'm3',
      months: 3,
      period_days: 90,
      savings_pct: 10,
      price: { RUB: 807, USD: 1077, XTR: 537 },
    },
  ];
  const partner = {
    status: 'attached',
    ineligible_reason: null,
    attribution: {
      id: 'a1',
      partner_id: 'p1',
      partner_name: 'Vanya',
      slug: 'vanya',
      choice: 'discount',
      allowed_choices: ['days', 'discount'],
      bonus_days: 14,
      discount_pct: 30,
      expires_at: 2_000_000_000,
      attached_at: 1_900_000_000,
      is_returning: false,
    },
  };
  const baseChooser = {
    tier: 'solo',
    plan_id: 'm1',
    currency: 'RUB',
    offer_id: null,
    ref_bonus: null,
    continue_until: null,
    receipt: {
      tier: 'solo',
      is_gift: false,
      months: 1,
      method: 'sbp',
      recurring: true,
      next_renew_at: null,
      ref_days: 0,
      amount_text: '299 ₽',
      currency: 'RUB',
    },
  };

  assert.deepEqual(computePartnerDiscount(plans, baseChooser, partner), {
    originalText: '299 ₽',
    discountedText: '209 ₽',
    discountPct: 30,
  });
  assert.deepEqual(computePartnerDiscount(plans, { ...baseChooser, currency: 'USD' }, partner), {
    originalText: '$3.99',
    discountedText: '$2.79',
    discountPct: 30,
  });
  assert.equal(computePartnerDiscount(plans, { ...baseChooser, plan_id: 'm3' }, partner), null);
  assert.equal(computePartnerDiscount(plans, { ...baseChooser, tier: 'duo' }, partner), null);
  assert.equal(computePartnerDiscount(plans, { ...baseChooser, offer_id: 'off-1' }, partner), null);
  assert.equal(
    computePartnerDiscount(
      plans,
      { ...baseChooser, ref_bonus: { code: 'FRIEND', days: 7 } },
      partner,
    ),
    null,
  );
});
