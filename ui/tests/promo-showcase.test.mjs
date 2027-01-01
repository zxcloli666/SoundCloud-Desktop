import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { after, before, test } from 'node:test';
import { createUiVite } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('all 11 locales define clean New Year showcase copy with zero em or en dashes', async () => {
  const { PROMO_LOCALES } = await vite.ssrLoadModule('/src/promo-showcase/types.ts');
  const { NY_2027_COPY, PROMO_CHROME } = await vite.ssrLoadModule('/src/promo-showcase/copy.ts');

  assert.equal(PROMO_LOCALES.length, 11);
  assert.ok(PROMO_LOCALES.includes('zh'));

  for (const locale of PROMO_LOCALES) {
    const copy = NY_2027_COPY[locale];
    const chrome = PROMO_CHROME[locale];
    assert.ok(copy, `missing copy for ${locale}`);
    assert.ok(chrome, `missing chrome for ${locale}`);
    for (const field of [
      copy.badge,
      copy.title,
      copy.subtitle,
      copy.primaryCta,
      copy.secondaryCta,
    ]) {
      assert.equal(typeof field, 'string');
      assert.ok(field.trim().length > 0, `empty copy in ${locale}`);
      assert.ok(
        !field.includes('\u2014') && !field.includes('\u2013'),
        `dash in ${locale}: ${field}`,
      );
    }
    for (const field of [chrome.until, chrome.left, chrome.close, chrome.boxLabel]) {
      assert.ok(!field.includes('\u2014') && !field.includes('\u2013'), `dash in chrome ${locale}`);
    }
  }
});

test('schedule resolves standalone remote promo campaigns first, respects target/priority, and syncs live promo', async () => {
  const {
    NY_2027_STAR_BOX_PROMO,
    parseRemotePromoList,
    resolveActiveShowcase,
    formatPromoCountdown,
    resolvePromoLocale,
  } = await vite.ssrLoadModule('/src/promo-showcase/index.ts');

  const activeNow = 1_798_600_000;
  const fallback = resolveActiveShowcase({ nowSec: activeNow });
  assert.equal(fallback?.id, NY_2027_STAR_BOX_PROMO.id);
  assert.equal(fallback?.endsAt, 1_799_182_799);

  const extended = resolveActiveShowcase({
    nowSec: activeNow,
    livePromo: {
      id: 'ny-live',
      slug: 'ny2027',
      theme: 'newyear',
      badge: { ru: '', en: '' },
      title: { ru: '', en: '' },
      subtitle: { ru: '', en: '' },
      starts_at: 1_798_500_000,
      ends_at: 1_799_500_000,
      applies_to_gifts: true,
      applies_to_recurring: true,
    },
  });
  assert.equal(extended?.endsAt, 1_799_500_000);
  assert.equal(extended?.startsAt, 1_798_500_000);

  assert.equal(resolveActiveShowcase({ nowSec: 1_798_577_999 }), null);
  assert.equal(resolveActiveShowcase({ nowSec: 1_799_182_800 }), null);
  assert.equal(
    resolveActiveShowcase({ nowSec: activeNow, isDismissed: (id) => id === 'ny-2027' }),
    null,
  );

  const remoteSpecs = parseRemotePromoList([
    {
      id: 'spring-sale-2027',
      priority: 80,
      window: { from: '2027-03-01T00:00:00Z', until: '2027-03-10T00:00:00Z' },
      theme: 'spring',
      effect: { kind: 'petals', density: 1.1, speed: 0.9, wind: 0.4 },
      visual: { kind: 'star-box-3d', boxTheme: 'pink_y2k', interactive3d: true },
      copy: {
        en: {
          badge: 'Spring',
          title: 'Spring Sale',
          subtitle: 'Fresh styles on sale.',
          primaryCta: 'Open Box',
          secondaryCta: 'Styles',
        },
        zh: {
          badge: '春季',
          title: '春季特惠',
          subtitle: '全新装扮折扣中。',
          primaryCta: '打开礼盒',
          secondaryCta: '样式',
        },
      },
      primaryAction: { kind: 'star-box' },
      secondaryAction: { kind: 'route', route: '/star?tab=style' },
      dismissible: true,
      target: { minAppVersion: '10.0.0', nonStarOnly: true },
    },
  ]);
  assert.equal(remoteSpecs.length, 1);
  assert.equal(remoteSpecs[0].effect.kind, 'petals');
  assert.equal(remoteSpecs[0].visual.boxTheme, 'pink_y2k');
  assert.deepEqual(remoteSpecs[0].primaryAction, { kind: 'star-box' });
  assert.deepEqual(remoteSpecs[0].secondaryAction, { kind: 'route', route: '/star?tab=style' });
  assert.equal(remoteSpecs[0].copy.zh?.title, '春季特惠');

  const springNow = Math.floor(Date.parse('2027-03-05T12:00:00Z') / 1000);
  const pickedRemote = resolveActiveShowcase({
    nowSec: springNow,
    remoteSpecs,
    isStar: false,
    appVersion: '10.2.1',
  });
  assert.equal(pickedRemote?.id, 'spring-sale-2027');

  const hiddenForStar = resolveActiveShowcase({
    nowSec: springNow,
    remoteSpecs,
    isStar: true,
    appVersion: '10.2.1',
  });
  assert.equal(hiddenForStar, null);

  const hiddenForOldApp = resolveActiveShowcase({
    nowSec: springNow,
    remoteSpecs,
    isStar: false,
    appVersion: '9.9.0',
  });
  assert.equal(hiddenForOldApp, null);

  const hiddenForEmptyApp = resolveActiveShowcase({
    nowSec: springNow,
    remoteSpecs,
    isStar: false,
    appVersion: '',
  });
  assert.equal(hiddenForEmptyApp, null);

  const hiddenForInvalidApp = resolveActiveShowcase({
    nowSec: springNow,
    remoteSpecs,
    isStar: false,
    appVersion: 'dev',
  });
  assert.equal(hiddenForInvalidApp, null);

  const rejectedProtocolRelative = parseRemotePromoList([
    {
      id: 'bad-route-promo',
      priority: 90,
      window: { from: '2027-03-01T00:00:00Z', until: '2027-03-10T00:00:00Z' },
      theme: 'sale',
      effect: { kind: 'none' },
      visual: { kind: 'none' },
      copy: {
        en: { badge: 'Sale', title: 'Bad', subtitle: 'Bad', primaryCta: 'Go' },
      },
      primaryAction: { kind: 'route', route: '//evil.host/phish' },
      dismissible: true,
    },
  ]);
  assert.equal(rejectedProtocolRelative.length, 0);

  const src = readFileSync(resolve('src/promo-showcase/PromoShowcase.tsx'), 'utf8');
  assert.ok(src.includes("rpc('promo.list')"));
  assert.ok(!src.includes('news.banner') && !src.includes('news.announcement'));

  const shellSrc = readFileSync(resolve('src/shell/AppShell.tsx'), 'utf8');
  const homeSrc = readFileSync(resolve('src/home/HomePage.tsx'), 'utf8');
  const overlayCss = readFileSync(resolve('src/promo-showcase/PromoShowcaseOverlay.css'), 'utf8');
  assert.ok(shellSrc.includes('<PromoShowcase'));
  assert.ok(shellSrc.includes('<PromoShowcase dockHidden={deckChrome} />'));
  assert.ok(!homeSrc.includes('PromoShowcase'));
  assert.ok(overlayCss.includes('position: absolute;'));
  assert.ok(
    overlayCss.includes('html[data-mobile] .ps-overlay[data-dock-hidden="1"]'),
    'mobile promo clears the tab bar when the player dock is hidden',
  );

  assert.equal(resolvePromoLocale('zh-CN'), 'zh');
  assert.equal(resolvePromoLocale('ru-RU'), 'ru');
  assert.equal(resolvePromoLocale('ja'), 'en');

  const finalHours = formatPromoCountdown(1_799_182_799, (1_799_182_799 - 3_665) * 1000, 'en');
  assert.equal(finalHours, '01:01:05 left');
  const multiDay = formatPromoCountdown(1_799_182_799, activeNow * 1000, 'ru');
  assert.match(multiDay, /^До /);
  assert.equal(formatPromoCountdown(1_799_182_799, 1_799_182_800 * 1000, 'en'), '');
});

test('all particle presets register cleanly and PromoShowcase exports mountable component', async () => {
  const { EFFECT_REGISTRY, createEffectScene } = await vite.ssrLoadModule(
    '/src/promo-showcase/effects/index.ts',
  );
  const mod = await vite.ssrLoadModule('/src/promo-showcase/index.ts');

  assert.deepEqual(Object.keys(EFFECT_REGISTRY).sort(), [
    'confetti',
    'petals',
    'snow',
    'sparks',
    'stars',
  ]);
  for (const kind of Object.keys(EFFECT_REGISTRY)) {
    const scene = createEffectScene(
      { kind },
      { width: 800, height: 220, isLight: false, quality: 1 },
    );
    assert.ok(scene);
    scene.step(0.016, 1, {
      x: 120,
      y: 80,
      nx: -0.2,
      ny: -0.1,
      vx: 300,
      vy: 40,
      inside: true,
      boxHover: false,
    });
    scene.resize(960, 240);
  }
  assert.equal(
    createEffectScene({ kind: 'none' }, { width: 800, height: 220, isLight: false, quality: 1 }),
    null,
  );
  assert.equal(typeof mod.PromoShowcase, 'object');
});
