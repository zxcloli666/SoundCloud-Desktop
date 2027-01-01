import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

let vite;

const EXPECTED_KEYS = [
  'studioBadge',
  'studioCardSubHome',
  'studioCardSubProfile',
  'studioCardTitle',
  'studioChipGeo',
  'studioChipPromo',
  'studioChipSoundMap',
  'studioChipXray',
  'studioDismiss',
  'studioNav',
  'studioOpenCta',
  'studioOpenInStudio',
];

function createMemoryStorage() {
  const store = new Map();
  return {
    getItem: (key) => (store.has(key) ? store.get(key) : null),
    setItem: (key, value) => {
      store.set(key, String(value));
    },
    removeItem: (key) => {
      store.delete(key);
    },
    clear: () => {
      store.clear();
    },
  };
}

before(async () => {
  vite = await createUiVite();
  globalThis.window.localStorage = createMemoryStorage();
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
});

after(async () => {
  await vite.close();
});

test('all 11 studio locales define identical keys with zero em or en dashes and are wired in lang/*', async () => {
  const dir = uiPath('src/i18n/locales/studio');
  const files = readdirSync(dir)
    .filter((name) => name.endsWith('.ts'))
    .sort();
  assert.equal(files.length, 11);

  for (const file of files) {
    const code = file.replace(/\.ts$/, '');
    const cap = code[0].toUpperCase() + code.slice(1);
    const mod = await vite.ssrLoadModule(`/src/i18n/locales/studio/${file}`);
    const obj = mod[`studio${cap}`];
    assert.ok(obj, `missing export studio${cap}`);
    assert.deepEqual(Object.keys(obj).sort(), EXPECTED_KEYS, `key mismatch in ${file}`);
    for (const key of EXPECTED_KEYS) {
      const value = obj[key];
      assert.equal(typeof value, 'string', `${file}:${key} must be string`);
      assert.ok(value.trim().length > 0, `empty value in ${file}:${key}`);
      assert.ok(
        !value.includes('\u2014') && !value.includes('\u2013'),
        `dash found in ${file}:${key}`,
      );
    }

    const langSrc = readFileSync(uiPath(`src/i18n/lang/${file}`), 'utf8');
    assert.ok(langSrc.includes(`studio${cap}`), `src/i18n/lang/${file} must spread studio${cap}`);
  }
});

test('APP_LINKS.portalStudio and studio dismiss keys match contract', async () => {
  const { APP_LINKS } = await vite.ssrLoadModule('/src/core/links.ts');
  const { getArtistStudioUrl, STUDIO_DISMISS_KEYS } =
    await vite.ssrLoadModule('/src/studio/index.ts');

  assert.equal(APP_LINKS.portalStudio, 'https://portal.getsoundcloud.app/studio');
  assert.equal(getArtistStudioUrl(), 'https://portal.getsoundcloud.app/studio');
  assert.deepEqual(STUDIO_DISMISS_KEYS, {
    home: 'scd.artistStudio.homeDismissed',
    profile: 'scd.artistStudio.profileDismissed',
  });
});

test('SidebarStudioItem hides when non-artist and renders when artist', async () => {
  const { SidebarStudioItem } = await vite.ssrLoadModule('/src/studio/index.ts');

  const hiddenHtml = renderToStaticMarkup(
    createElement(SidebarStudioItem, {
      collapsed: false,
      visible: false,
      label: 'Artist Studio',
    }),
  );
  assert.equal(hiddenHtml, '');

  const visibleHtml = renderToStaticMarkup(
    createElement(SidebarStudioItem, {
      collapsed: false,
      visible: true,
      label: 'Artist Studio',
    }),
  );
  assert.ok(visibleHtml.includes('data-nav="studio"'));
  assert.ok(visibleHtml.includes('Artist Studio'));
});

test('StudioCard renders home and profile variants cleanly with chips, CTA, and dismiss control', async () => {
  const { StudioCard } = await vite.ssrLoadModule('/src/studio/index.ts');

  const labels = {
    badge: 'Artist',
    title: 'Artist Studio',
    subtitle: 'Your tracks have a studio.',
    chips: ['X-Ray', 'Sound Map', 'Geo', 'Promo'],
    cta: 'Open Studio',
    dismissAria: 'Hide',
  };

  for (const variant of ['home', 'profile']) {
    const html = renderToStaticMarkup(
      createElement(StudioCard, {
        variant,
        labels,
        onOpen: () => {},
        onDismiss: () => {},
      }),
    );
    assert.ok(html.includes('data-ui="artist-studio-card"'));
    assert.ok(html.includes(`data-variant="${variant}"`));
    assert.ok(html.includes('data-ui="artist-studio-open"'));
    assert.ok(html.includes('data-ui="artist-studio-dismiss"'));
    assert.ok(html.includes('X-Ray'));
    assert.ok(html.includes('Open Studio'));
  }
});

test('all 5 artist-only entry surfaces wire strict gating and centralized portal link', () => {
  const sidebarSrc = readFileSync(uiPath('src/shell/Sidebar.tsx'), 'utf8');
  const homeSrc = readFileSync(uiPath('src/home/HomePage.tsx'), 'utf8');
  const userPageSrc = readFileSync(uiPath('src/people/UserPage.tsx'), 'utf8');
  const userHeroSrc = readFileSync(uiPath('src/people/UserHeroSection.tsx'), 'utf8');
  const uploadDialogSrc = readFileSync(uiPath('src/upload/UploadTrackDialog.tsx'), 'utf8');
  const uploadStatusSrc = readFileSync(uiPath('src/upload/UploadStatus.tsx'), 'utf8');

  assert.ok(sidebarSrc.includes('<SidebarStudioItem'));
  assert.ok(homeSrc.includes('!isArtist || homeDismissed'));
  assert.ok(homeSrc.includes('variant="home"'));
  assert.ok(userPageSrc.includes('!isOwn || !isArtist || profileDismissed'));
  assert.ok(userPageSrc.includes('variant="profile"'));
  assert.ok(userHeroSrc.includes('hero.is_own_profile && isArtist'));
  assert.ok(userHeroSrc.includes('data-ui="profile-studio-btn"'));
  assert.ok(uploadDialogSrc.includes("lastSharing === 'public'"));
  assert.ok(uploadStatusSrc.includes('data-ui="upload-open-studio"'));
  assert.ok(uploadStatusSrc.includes('isPublic &&'));

  for (const src of [
    sidebarSrc,
    homeSrc,
    userPageSrc,
    userHeroSrc,
    uploadDialogSrc,
    uploadStatusSrc,
  ]) {
    assert.ok(!src.includes('portal.getsoundcloud.app'), 'hardcoded portal URL outside links.ts');
  }
});
