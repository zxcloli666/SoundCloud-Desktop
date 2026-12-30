import assert from 'node:assert/strict';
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

test('schedule resolves remote showcase first, syncs live promo end, and hides expired or dismissed', async () => {
  const {
    NY_2027_STAR_BOX_PROMO,
    parseRemoteShowcase,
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
    resolveActiveShowcase({ nowSec: activeNow, isDismissed: (id) => id === 'ny-2027-star-box' }),
    null,
  );

  const remote = parseRemoteShowcase({
    id: 'spring-sale-2027',
    kind: 'banner',
    publishedAt: '2027-03-01T00:00:00Z',
    window: { from: '2027-03-01T00:00:00Z', until: '2027-03-10T00:00:00Z' },
    showcase: {
      theme: 'spring',
      effect: { kind: 'petals', density: 1.1, speed: 0.9, wind: 0.4 },
      visual: { kind: 'star-box-3d', boxTheme: 'pink_y2k', interactive3d: true },
      secondaryAction: {
        kind: 'route',
        route: '/star?tab=style',
        label: { en: 'Styles', ru: 'Стили', zh: '样式' },
      },
    },
    text: {
      en: { badge: 'Spring', title: 'Spring Sale', summary: 'Fresh styles on sale.' },
      zh: { badge: '春季', title: '春季特惠', summary: '全新装扮折扣中。' },
    },
    actions: [
      {
        id: 'open-box',
        type: 'route',
        target: 'star',
        intent: 'gift',
        label: { en: 'Open Box', zh: '打开礼盒' },
      },
    ],
  });
  assert.ok(remote);
  assert.equal(remote.effect.kind, 'petals');
  assert.equal(remote.visual.boxTheme, 'pink_y2k');
  assert.deepEqual(remote.primaryAction, { kind: 'star-box' });
  assert.deepEqual(remote.secondaryAction, { kind: 'route', route: '/star?tab=style' });
  assert.equal(remote.copy.zh?.title, '春季特惠');

  const springNow = Math.floor(Date.parse('2027-03-05T12:00:00Z') / 1000);
  const pickedRemote = resolveActiveShowcase({ nowSec: springNow, remoteSpec: remote });
  assert.equal(pickedRemote?.id, 'spring-sale-2027');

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
