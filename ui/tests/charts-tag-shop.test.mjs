import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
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

test('all 10 star shop locales share identical keys, placeholders, and zero em/en dashes', async () => {
  const dir = uiPath('src/i18n/locales/star/shop');
  const files = readdirSync(dir)
    .filter((name) => name.endsWith('.ts'))
    .sort();
  assert.equal(files.length, 10);

  const enMod = await vite.ssrLoadModule('/src/i18n/locales/star/shop/en.ts');
  const enObj = enMod.starShopEn;
  const enKeys = Object.keys(enObj).sort();
  const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  for (const file of files) {
    const code = file.replace(/\.ts$/, '');
    const cap = code[0].toUpperCase() + code.slice(1);
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/star/shop/${file}`);
    const obj = mod[`starShop${cap}`];
    assert.ok(obj, `missing export starShop${cap}`);
    assert.deepEqual(Object.keys(obj).sort(), enKeys, `key mismatch in ${file}`);
    for (const key of enKeys) {
      const value = obj[key];
      assert.equal(typeof value, 'string', `${file}:${key} must be string`);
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

test('tag shop formatters handle bps precision, currencies, and method filtering', async () => {
  const { formatChanceBps, formatPriceForCurrency, availableMethodsForPrices } =
    await vite.ssrLoadModule('/src/star/tags-shop/format.ts');

  assert.equal(formatChanceBps(0), '0%');
  assert.equal(formatChanceBps(15), '0.15%');
  assert.equal(formatChanceBps(50), '0.5%');
  assert.equal(formatChanceBps(500), '5%');
  assert.equal(formatChanceBps(10000), '100%');

  const prices = { price_rub: 199, price_usd_cents: 299, price_xtr: null };
  assert.equal(formatPriceForCurrency(prices, 'RUB'), '199 ₽');
  assert.equal(formatPriceForCurrency(prices, 'USD'), '$2.99');
  assert.equal(formatPriceForCurrency(prices, 'XTR'), null);

  const methods = [
    { id: 'sbp', currency: 'RUB' },
    { id: 'card_intl', currency: 'USD' },
    { id: 'stars', currency: 'XTR' },
  ];
  assert.deepEqual(
    availableMethodsForPrices(methods, prices).map((m) => m.id),
    ['sbp', 'card_intl'],
  );
});

test('all 7 special tag styles render distinct pills and CSS has no forbidden prefixes', async () => {
  const { SPECIAL_TAG_STYLES, CustomTagPill } = await vite.ssrLoadModule(
    '/src/tags/UserTagBadge.tsx',
  );
  const expected = [
    'xmas26',
    'holo',
    'prism',
    'ember',
    'cyber_glitch',
    'legendary_gold',
    'mythic_void',
  ];
  assert.deepEqual(Object.keys(SPECIAL_TAG_STYLES), expected);

  for (const style of expected) {
    const html = renderToStaticMarkup(createElement(CustomTagPill, { label: 'VIP', style }));
    assert.ok(html.includes(`sc-tag--${style}`), `missing class for ${style}`);
  }

  for (const rel of [
    'src/tags/tags.css',
    'src/star/tags-shop/tags-shop.css',
    'src/star/profile-style/profile-style.css',
    'src/nick/NickStyleEditor.css',
    'src/discover/DiscoverCharts.css',
  ]) {
    const css = readFileSync(join(uiPath(), rel), 'utf8');
    assert.ok(!css.includes('-webkit-backdrop-filter'), `forbidden prefix in ${rel}`);
  }
});

test('StarHeader renders STAR, Style and Tags tab switcher', async () => {
  const { StarHeader } = await vite.ssrLoadModule('/src/star/StarHeader.tsx');
  const html = renderToStaticMarkup(
    createElement(StarHeader, { tab: 'style', onTabChange: () => {} }),
  );
  assert.ok(html.includes('data-ui="star-tab-style"'));
  assert.ok(html.includes('data-ui="star-tab-tags"'));
  assert.ok(html.includes('STAR'));
  assert.ok(html.includes('Style'));
  assert.ok(html.includes('Tags'));
});

test('sc-nick-unifraktur bundles Cyrillic woff2 and StyledNick renders fallback cleanly', async () => {
  const css = readFileSync(join(uiPath(), 'src/nick/nick-fonts.css'), 'utf8');
  assert.ok(css.includes('/fonts/nicknames/unifraktur-cyr.woff2'));
  assert.ok(css.includes('U+0401, U+0410-044F, U+0451'));

  const woff2 = readFileSync(join(uiPath(), 'public/fonts/nicknames/unifraktur-cyr.woff2'));
  assert.equal(woff2.subarray(0, 4).toString('ascii'), 'wOF2');

  const { presetFontFamily } = await vite.ssrLoadModule('/src/nick/useNickStyle.ts');
  assert.equal(presetFontFamily('unifraktur'), '"sc-nick-unifraktur", serif');

  const { StyledNick } = await vite.ssrLoadModule('/src/nick/StyledNick.tsx');
  const html = renderToStaticMarkup(
    createElement(StyledNick, { userId: 'soundcloud:users:42', name: 'Астольфо', compact: true }),
  );
  assert.ok(html.includes('Астольфо'));
});
