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
  const { SPECIAL_TAG_STYLES, CustomTagPill, UserTagBadge } = await vite.ssrLoadModule(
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

  const singleHtml = renderToStaticMarkup(
    createElement(UserTagBadge, {
      userId: 'soundcloud:users:42',
      tag: {
        user_urn: '42',
        role: 'developer',
        custom_label: 'Developed',
        gradient: 'aurora',
        style: null,
        active_tag_id: null,
      },
    }),
  );
  assert.equal((singleHtml.match(/data-ui="user-tag"/g) ?? []).length, 1);
  assert.ok(singleHtml.includes('Developed'));
  assert.ok(!singleHtml.includes('sc-tag--developer'));

  const roleOnlyHtml = renderToStaticMarkup(
    createElement(UserTagBadge, {
      userId: 'soundcloud:users:42',
      tag: {
        user_urn: '42',
        role: 'moderator',
        custom_label: null,
        gradient: null,
        style: null,
        active_tag_id: null,
      },
    }),
  );
  assert.equal(roleOnlyHtml, '');

  for (const rel of [
    'src/tags/tags.css',
    'src/star/tags-shop/tags-shop.css',
    'src/star/tags-shop/tags-shop-catalog.css',
    'src/star/tags-shop/tags-shop-controls.css',
    'src/star/tags-shop/tags-shop-price-pop.css',
    'src/star/tags-shop/tags-shop-shelves.css',
    'src/star/profile-style/profile-style.css',
    'src/nick/NickStyleEditor.css',
    'src/discover/DiscoverCharts.css',
  ]) {
    const css = readFileSync(join(uiPath(), rel), 'utf8');
    assert.ok(!css.includes('-webkit-backdrop-filter'), `forbidden prefix in ${rel}`);
  }
});

test('tag gradients fall back for unknown styles and malformed stored colors', async () => {
  const { resolveTagGradientColors, DEFAULT_TAG_COLORS } =
    await vite.ssrLoadModule('/src/tags/tagStyles.ts');
  for (const gradient of [
    'constructor',
    '__proto__',
    'custom:red,blue',
    'custom:#112233,#445566,#778899',
  ]) {
    assert.deepEqual(resolveTagGradientColors(gradient), DEFAULT_TAG_COLORS);
  }
  assert.deepEqual(resolveTagGradientColors('custom: #112233, #ABCDEF '), ['#112233', '#ABCDEF']);
});

test('tag shop catalog defaults to legendary first, splits exclusives above regular, and filters cleanly', async () => {
  const { DEFAULT_CATALOG_PREFS, filterAndSortSkus, partitionCatalog, countByRarity } =
    await vite.ssrLoadModule('/src/star/tags-shop/catalogLogic.ts');
  const { SkuCatalogGrid } = await vite.ssrLoadModule('/src/star/tags-shop/SkuCatalogGrid.tsx');

  const mkSku = (over) => ({
    id: over.id,
    slug: over.slug ?? over.id,
    label: over.label ?? over.id,
    description: null,
    rarity: over.rarity,
    gradient: null,
    style: null,
    sale_mode: over.sale_mode ?? 'permanent',
    price_rub: over.price_rub ?? 99,
    price_usd_cents: over.price_usd_cents ?? 199,
    price_xtr: null,
    starts_at: null,
    ends_at: over.ends_at ?? null,
    stock_limit: null,
    stock_sold: 0,
    remaining_stock: null,
    owned: over.owned ?? false,
    available: over.available ?? true,
    sort_order: over.sort_order ?? 0,
  });

  const skus = [
    mkSku({ id: 'perm-common', label: 'zzz', rarity: 'common', price_rub: 79, sort_order: 1 }),
    mkSku({ id: 'perm-leg', label: 'god', rarity: 'legendary', price_rub: 599, sort_order: 20 }),
    mkSku({ id: 'perm-epic', label: 'void', rarity: 'epic', price_rub: 299, sort_order: 10 }),
    mkSku({
      id: 'rot-common',
      label: 'drift',
      rarity: 'common',
      sale_mode: 'rotating',
      price_rub: 129,
      ends_at: 2_000_000_000,
      sort_order: 2,
    }),
    mkSku({
      id: 'rot-leg',
      label: 'solar',
      rarity: 'legendary',
      sale_mode: 'rotating',
      price_rub: 699,
      ends_at: 1_900_000_000,
      sort_order: 30,
    }),
    mkSku({
      id: 'lim-owned',
      label: 'ice',
      rarity: 'rare',
      sale_mode: 'limited',
      price_rub: 249,
      owned: true,
    }),
  ];

  const sorted = filterAndSortSkus(skus, DEFAULT_CATALOG_PREFS, '', 'RUB');
  assert.deepEqual(
    sorted.map((s) => s.id),
    ['rot-leg', 'perm-leg', 'perm-epic', 'lim-owned', 'rot-common', 'perm-common'],
  );

  const { exclusive, regular } = partitionCatalog(sorted);
  assert.deepEqual(
    exclusive.map((s) => s.id),
    ['rot-leg', 'lim-owned', 'rot-common'],
  );
  assert.deepEqual(
    regular.map((s) => s.id),
    ['perm-leg', 'perm-epic', 'perm-common'],
  );

  const filtered = filterAndSortSkus(
    skus,
    { ...DEFAULT_CATALOG_PREFS, rarities: ['legendary', 'epic'], priceMax: 600, hideOwned: true },
    '',
    'RUB',
  );
  assert.deepEqual(
    filtered.map((s) => s.id),
    ['perm-leg', 'perm-epic'],
  );

  const counts = countByRarity(skus, { ...DEFAULT_CATALOG_PREFS, hideOwned: true }, '', 'RUB');
  assert.deepEqual(counts, { legendary: 2, epic: 1, rare: 0, common: 2 });

  const html = renderToStaticMarkup(
    createElement(SkuCatalogGrid, {
      skus,
      methods: [{ id: 'sbp', currency: 'RUB' }],
      onBuy: () => {},
      onFocusCases: () => {},
    }),
  );
  const exclIdx = html.indexOf('data-ui="tag-shop-exclusives"');
  const regIdx = html.indexOf('data-ui="tag-shop-regular-shelf"');
  assert.ok(exclIdx > 0 && regIdx > exclIdx, 'exclusives shelf must render above regular shelf');
  assert.ok(
    html.indexOf('data-sku-id="rot-leg"') < html.indexOf('data-sku-id="rot-common"'),
    'exclusives shelf must render legendary before common',
  );
  assert.ok(
    html.indexOf('data-sku-id="perm-leg"') < html.indexOf('data-sku-id="perm-common"'),
    'regular shelf must render legendary before common',
  );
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
