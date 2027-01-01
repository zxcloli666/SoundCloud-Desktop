import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createUiVite } from './harness.mjs';

let vite;
let translate;

before(async () => {
  vite = await createUiVite();
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  await i18n.ensureLocale('en');
  await i18n.ensureLocale('ru');
  translate = (lang) => (key, vars) => i18n.translate(lang, key, vars);
});

after(async () => {
  await vite.close();
});

test('monthsFromPlan and formatRenewalCadence handle 1m, 3m, 12m, and custom periods', async () => {
  const { monthsFromPlan, formatRenewalCadence, formatRenewalPlan } = await vite.ssrLoadModule(
    '/src/star/renewalFormat.ts',
  );

  assert.equal(monthsFromPlan('m1', 30), 1);
  assert.equal(monthsFromPlan('m3', 90), 3);
  assert.equal(monthsFromPlan('m12', 365), 12);
  assert.equal(monthsFromPlan(null, 90), 3);
  assert.equal(monthsFromPlan(null, 365), 12);
  assert.equal(monthsFromPlan(null, 30), 1);

  const tEn = translate('en');
  const tRu = translate('ru');
  assert.equal(formatRenewalCadence(tEn, 30), 'Charged automatically every month');
  assert.equal(formatRenewalCadence(tEn, 90), 'Charged automatically every 3 months');
  assert.equal(formatRenewalCadence(tEn, 365), 'Charged automatically once a year');
  assert.equal(formatRenewalCadence(tEn, 14), 'Charged automatically every 14 days');
  assert.equal(formatRenewalCadence(tRu, 90), 'Спишется автоматически раз в 3 мес.');
  assert.equal(formatRenewalCadence(tRu, 365), 'Спишется автоматически раз в год');

  assert.equal(formatRenewalPlan(tEn, 'duo', 'm3', 90), 'Duo · 3 mo');
  assert.equal(formatRenewalPlan(tRu, 'family', 'm12', 365), 'Family · 12 мес.');
  assert.equal(formatRenewalPlan(tRu, undefined, null, 30), 'Личный · 1 мес.');
});

test('switchRenewalNoticeKey distinguishes tier switches, recurring replacements, and same-tier one-offs', async () => {
  const { switchRenewalNoticeKey } = await vite.ssrLoadModule('/src/star/renewalFormat.ts');

  const soloMonthly = {
    at: 1_800_000_000,
    amount_minor: 299,
    currency: 'RUB',
    period_days: 30,
    method: 'card_ru',
    trial: false,
    relink: false,
    needs_confirm: false,
    continue: null,
    tier: 'solo',
    plan_id: 'm1',
  };

  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'solo',
      plan_id: 'm3',
      method_id: 'card_ru',
      recurring: false,
      is_gift: false,
    }),
    null,
  );
  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'solo',
      plan_id: 'm3',
      method_id: 'card_ru',
      recurring: true,
      is_gift: false,
    }),
    'spSwitchAutoRenewReplace',
  );
  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'solo',
      plan_id: 'm1',
      method_id: 'sbp',
      recurring: true,
      is_gift: false,
    }),
    'spSwitchAutoRenewReplace',
  );
  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'duo',
      plan_id: 'm1',
      method_id: 'card_ru',
      recurring: false,
      is_gift: false,
    }),
    'spSwitchAutoRenewCancel',
  );
  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'family',
      plan_id: 'm12',
      method_id: 'card_ru',
      recurring: true,
      is_gift: false,
    }),
    'spSwitchAutoRenewReplace',
  );
  assert.equal(
    switchRenewalNoticeKey(soloMonthly, {
      tier: 'duo',
      plan_id: 'm1',
      method_id: 'card_ru',
      recurring: false,
      is_gift: true,
    }),
    null,
  );
});
