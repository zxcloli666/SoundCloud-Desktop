import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createUiVite, uiPath } from './harness.mjs';

const PROMO_KEYS = [
  'spPromoBonusTagChip',
  'spPromoBonusLineLabel',
  'spPromoBonusLineValue',
  'spPromoBonusDroppedTitle',
  'spPromoBonusOpenStyle',
  'spPromoBonusFallbackDays',
  'spPromoBonusFallbackHint',
];

let vite;

before(async () => {
  vite = await createUiVite();
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
});

after(async () => {
  await vite.close();
});

test('all 11 star core locales define promo keys with matching placeholders and zero dashes', async () => {
  const dir = uiPath('src/i18n/locales/star/core');
  const files = readdirSync(dir)
    .filter((name) => name.endsWith('.ts'))
    .sort();
  assert.equal(files.length, 11);

  const enMod = await vite.ssrLoadModule('/src/i18n/locales/star/core/en.ts');
  const enObj = enMod.starCoreEn;
  const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  for (const file of files) {
    const code = file.replace(/\.ts$/, '');
    const cap = code[0].toUpperCase() + code.slice(1);
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/star/core/${file}`);
    const obj = mod[`starCore${cap}`];
    assert.ok(obj, `missing export starCore${cap}`);
    for (const key of PROMO_KEYS) {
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

test('partner discount uses list_price and avoids double-discounting active promos', async () => {
  const { computePartnerDiscount } = await vite.ssrLoadModule('/src/star/partner.ts');

  const promoPlans = [
    {
      id: 'm1',
      months: 1,
      period_days: 30,
      savings_pct: 0,
      price: { RUB: 224, USD: 299, XTR: 149 },
      list_price: { RUB: 299, USD: 399, XTR: 199 },
      promo_discount_pct: 25,
      bonus_tag: null,
    },
  ];
  const chooser = {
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
      amount_text: '224 ₽',
      list_amount_text: '299 ₽',
      promo_discount_pct: 25,
      bonus_tag: null,
      currency: 'RUB',
    },
  };
  const makePartner = (discountPct) => ({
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
      discount_pct: discountPct,
      expires_at: 2_000_000_000,
      attached_at: 1_900_000_000,
      is_returning: false,
    },
  });

  assert.equal(computePartnerDiscount(promoPlans, chooser, makePartner(20)), null);
  assert.equal(computePartnerDiscount(promoPlans, chooser, makePartner(25)), null);
  assert.deepEqual(computePartnerDiscount(promoPlans, chooser, makePartner(30)), {
    originalText: '299 ₽',
    discountedText: '209 ₽',
    discountPct: 30,
  });
  assert.deepEqual(
    computePartnerDiscount(promoPlans, { ...chooser, currency: 'USD' }, makePartner(30)),
    {
      originalText: '$3.99',
      discountedText: '$2.79',
      discountPct: 30,
    },
  );

  const nonRecurringPromo = {
    id: 'p1',
    slug: 'ny2027',
    theme: 'newyear',
    badge: { ru: 'Новый год', en: 'New Year' },
    title: { ru: 'Скидка 25%', en: '25% off' },
    subtitle: { ru: '', en: '' },
    starts_at: null,
    ends_at: null,
    applies_to_gifts: false,
    applies_to_recurring: false,
  };
  assert.deepEqual(
    computePartnerDiscount(
      promoPlans,
      { ...chooser, recurring: true, promo: nonRecurringPromo },
      makePartner(20),
    ),
    {
      originalText: '299 ₽',
      discountedText: '239 ₽',
      discountPct: 20,
    },
  );
  assert.deepEqual(
    computePartnerDiscount(
      promoPlans,
      {
        ...chooser,
        recurring: true,
        promo: nonRecurringPromo,
        plans: [
          {
            id: 'm1',
            months: 1,
            period_days: 30,
            savings_pct: 0,
            price_text: '299 ₽',
            list_price_text: null,
            per_month_text: null,
            selected: true,
            promo_discount_pct: 0,
            bonus_tag: null,
          },
        ],
      },
      makePartner(20),
    ),
    {
      originalText: '299 ₽',
      discountedText: '239 ₽',
      discountPct: 20,
    },
  );
  assert.equal(
    computePartnerDiscount(
      promoPlans,
      {
        ...chooser,
        receipt: { ...chooser.receipt, is_gift: true },
        promo: nonRecurringPromo,
      },
      makePartner(30),
    ),
    null,
  );
});

test('promo UI modules load cleanly', async () => {
  const promoMod = await vite.ssrLoadModule('/src/star/PromoBanner.tsx');
  const termMod = await vite.ssrLoadModule('/src/star/TermPanel.tsx');
  const receiptMod = await vite.ssrLoadModule('/src/star/Receipt.tsx');
  const successMod = await vite.ssrLoadModule('/src/star/SuccessView.tsx');
  assert.equal(typeof promoMod.PromoBanner, 'object');
  assert.equal(typeof termMod.TermPanel, 'object');
  assert.equal(typeof receiptMod.Receipt, 'object');
  assert.equal(typeof successMod.SuccessView, 'object');
});
