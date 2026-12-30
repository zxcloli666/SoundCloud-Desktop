import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const ALL_LANGS = ['en', 'ru', 'es', 'fr', 'ko', 'pt', 'tr', 'uk', 'de', 'ar', 'zh'];

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

function makeSnap(overrides = {}) {
  return {
    hasStatus: true,
    phase: 'synced',
    cooling: false,
    pendingCount: 0,
    failedOnly: 0,
    delayedCount: 0,
    deadCount: 0,
    retryInSec: null,
    actions: [],
    ...overrides,
  };
}

test('buildSyncCopy names specific delayed actions in RU with proper pluralization', async () => {
  const { ensureLocale, translate } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { buildSyncCopy, formatActionCount } = await vite.ssrLoadModule('/src/sync/syncCopy.ts');
  await ensureLocale('ru');
  const t = (key, vars) => translate('ru', key, vars);

  assert.equal(formatActionCount(t, 'ru', 'likes', 1), '1 лайк');
  assert.equal(formatActionCount(t, 'ru', 'likes', 2), '2 лайка');
  assert.equal(formatActionCount(t, 'ru', 'likes', 5), '5 лайков');
  assert.equal(formatActionCount(t, 'ru', 'likes', 21), '21 лайк');
  assert.equal(formatActionCount(t, 'ru', 'likes', 27), '27 лайков');
  assert.equal(formatActionCount(t, 'ru', 'playlists', 2), '2 плейлиста');
  assert.equal(formatActionCount(t, 'ru', 'follows', 3), '3 подписки');

  const likesOnly = buildSyncCopy(
    makeSnap({
      phase: 'delayed',
      pendingCount: 27,
      delayedCount: 27,
      retryInSec: 1680,
      actions: [
        {
          kind: 'likes',
          pending_count: 27,
          delayed_count: 27,
          failed_count: 0,
          dead_count: 0,
          retry_in_sec: 1680,
        },
      ],
    }),
    'ru',
    t,
  );
  assert.equal(likesOnly.label, '27 лайков · ~28 мин');
  assert.match(likesOnly.hint, /Аккаунт работает/);
  assert.match(likesOnly.hint, /лайки/);
  assert.doesNotMatch(likesOnly.label, /ограничивает/i);
  assert.equal(likesOnly.action, undefined);
  assert.equal(likesOnly.items.length, 1);

  const mixed = buildSyncCopy(
    makeSnap({
      phase: 'delayed',
      pendingCount: 32,
      delayedCount: 29,
      retryInSec: 300,
      actions: [
        {
          kind: 'likes',
          pending_count: 27,
          delayed_count: 27,
          failed_count: 0,
          dead_count: 0,
          retry_in_sec: 1680,
        },
        {
          kind: 'playlists',
          pending_count: 2,
          delayed_count: 2,
          failed_count: 0,
          dead_count: 0,
          retry_in_sec: 300,
        },
        {
          kind: 'follows',
          pending_count: 3,
          delayed_count: 0,
          failed_count: 0,
          dead_count: 0,
          retry_in_sec: null,
        },
      ],
    }),
    'ru',
    t,
  );
  assert.equal(mixed.label, '29 ждут отправки · ~5 мин');
  assert.equal(mixed.items.length, 3);
  assert.equal(mixed.items[0].label, '27 лайков');
  assert.equal(mixed.items[0].meta, '~28 мин');
  assert.equal(mixed.items[1].label, '2 плейлиста');
  assert.equal(mixed.items[1].meta, '~5 мин');
  assert.equal(mixed.items[2].label, '3 подписки');
  assert.equal(mixed.items[2].tone, 'syncing');
});

test('buildSyncCopy falls back cleanly when actions breakdown is empty', async () => {
  const { ensureLocale, translate } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { buildSyncCopy } = await vite.ssrLoadModule('/src/sync/syncCopy.ts');
  await ensureLocale('en');
  const t = (key, vars) => translate('en', key, vars);

  const fallback = buildSyncCopy(
    makeSnap({
      phase: 'delayed',
      pendingCount: 12,
      delayedCount: 12,
      retryInSec: 900,
      actions: [],
    }),
    'en',
    t,
  );
  assert.equal(fallback.label, '12 waiting · ~15 min');
  assert.match(fallback.hint, /Your account is connected/);
  assert.match(fallback.hint, /12/);
  assert.equal(fallback.action, undefined);

  const dead = buildSyncCopy(
    makeSnap({
      phase: 'dead',
      deadCount: 2,
      actions: [
        {
          kind: 'playlists',
          pending_count: 0,
          delayed_count: 0,
          failed_count: 0,
          dead_count: 2,
          retry_in_sec: null,
        },
      ],
    }),
    'en',
    t,
  );
  assert.equal(dead.label, '2 playlists not sent');
  assert.match(dead.hint, /playlist changes/);
  assert.equal(dead.action?.label, 'Retry');
});

test('all 10 locales contain calm sync copy without old limiting panic phrases', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const en = await ensureLocale('en');
  const syncKeys = Object.keys(en).filter(
    (k) => k.startsWith('sync') || k.startsWith('activitySync') || k === 'impDelayed',
  );
  assert.ok(syncKeys.length >= 40, `expected >= 40 sync keys, got ${syncKeys.length}`);

  for (const lang of ALL_LANGS) {
    const table = await ensureLocale(lang);
    for (const key of syncKeys) {
      assert.equal(typeof table[key], 'string', `missing ${key} in ${lang}`);
      assert.ok(table[key].trim().length > 0, `empty ${key} in ${lang}`);
    }
    assert.doesNotMatch(
      table.syncChipDelayed,
      /ограничивает|is limiting|está limitando|limite les requêtes/i,
    );
    assert.doesNotMatch(
      table.impDelayed,
      /ограничивает|is limiting|está limitando|limite les requêtes/i,
    );
  }
});

test('SyncStatusBadge renders interactive details button for delayed state and no ellipsis on SyncStatus.css descriptions', async () => {
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { SyncStatusBadge } = await vite.ssrLoadModule('/src/sync/SyncStatusChip.tsx');
  await ensureLocale('en');

  const snap = makeSnap({
    phase: 'delayed',
    pendingCount: 27,
    delayedCount: 27,
    retryInSec: 1680,
    actions: [
      {
        kind: 'likes',
        pending_count: 27,
        delayed_count: 27,
        failed_count: 0,
        dead_count: 0,
        retry_in_sec: 1680,
      },
    ],
  });

  const interactiveHtml = renderToStaticMarkup(
    createElement(SyncStatusBadge, { snap, withAction: true }),
  );
  assert.match(interactiveHtml, /<button[^>]*data-state="delayed"/);
  assert.match(interactiveHtml, /27 likes/);

  const staticHtml = renderToStaticMarkup(
    createElement(SyncStatusBadge, { snap, withAction: false }),
  );
  assert.match(staticHtml, /<span[^>]*data-state="delayed"/);

  const css = readFileSync(uiPath('src/sync/SyncStatus.css'), 'utf8');
  assert.doesNotMatch(css, /text-overflow\s*:\s*ellipsis/);
  assert.match(css, /\.sync-row__desc[\s\S]*white-space:\s*normal/);
});
