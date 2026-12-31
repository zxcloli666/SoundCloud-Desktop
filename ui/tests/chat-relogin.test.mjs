import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];
const NEW_KEYS = [
  'chReloginConfirmWith',
  'chReloginStepWaitingWith',
  'chReloginErrWrongAccount',
  'chReloginErrWrongAccountDesc',
];

let vite;
let sliceVersion = 0;

before(async () => {
  vite = await createUiVite();
  const { ensureLocale } = await vite.ssrLoadModule('/src/i18n/index.ts');
  await ensureLocale('en');
});

after(async () => {
  await vite.close();
});

function setSlice(store, key, value) {
  store.apply({ key, version: ++sliceVersion, value });
}

function makeAccount(overrides = {}) {
  return {
    loaded: true,
    owner_user_id: 'u1',
    urn: 'app:users:1',
    is_native: true,
    username: 'Loli',
    handle: null,
    avatar_url: null,
    banner_url: null,
    sc_connected: false,
    sc_user_id: null,
    sc_username: null,
    has_mobile_access: false,
    providers: [],
    enabled_providers: ['discord', 'telegram', 'google', 'apple'],
    ...overrides,
  };
}

function makeRelogin(overrides = {}) {
  return {
    phase: 'idle',
    stage: null,
    url: null,
    error: null,
    browser_failed: false,
    callback_slow: false,
    sealed: false,
    provider: null,
    keychain: {
      retries: 0,
      asking: false,
      failed: false,
      reset_open: false,
      reset_busy: false,
      reset_failed: false,
    },
    ...overrides,
  };
}

test('all 10 chat extra locales define new relogin keys with zero em/en dashes', () => {
  for (const locale of LOCALES) {
    const src = readFileSync(uiPath(`src/i18n/locales/chat/extra/${locale}.ts`), 'utf8');
    assert.ok(!src.includes('\u2014'), `${locale} contains em-dash`);
    assert.ok(!src.includes('\u2013'), `${locale} contains en-dash`);
    for (const key of NEW_KEYS) {
      assert.ok(src.includes(`${key}:`), `${locale} missing key ${key}`);
    }
  }
});

test('linkedReloginMethods filters by linked + enabled, dedupes, and avoids SC fallback for native accounts', async () => {
  const { linkedReloginMethods } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  assert.deepEqual(linkedReloginMethods(makeAccount({ loaded: false })), []);

  assert.deepEqual(
    linkedReloginMethods(
      makeAccount({
        sc_connected: false,
        providers: [
          {
            provider: 'google',
            display_name: 'Loli',
            username: 'loli@gmail.com',
            linked_at: '2026-01-01',
          },
          { provider: 'google', display_name: 'Dup', username: 'dup', linked_at: '2026-01-02' },
          { provider: 'telegram', display_name: 'TG', username: 'tg', linked_at: '2026-01-03' },
        ],
        enabled_providers: ['google', 'discord'],
      }),
    ),
    [{ id: 'google', handle: 'loli@gmail.com' }],
  );

  assert.deepEqual(
    linkedReloginMethods(
      makeAccount({
        sc_connected: true,
        sc_username: 'sc-user',
        providers: [
          {
            provider: 'soundcloud',
            display_name: 'SC',
            username: 'sc-user',
            linked_at: '2026-01-01',
          },
          {
            provider: 'discord',
            display_name: 'Disc',
            username: 'disc#1',
            linked_at: '2026-01-01',
          },
        ],
        enabled_providers: ['discord', 'google', 'telegram'],
      }),
    ),
    [
      { id: 'soundcloud', handle: 'sc-user' },
      { id: 'discord', handle: 'disc#1' },
    ],
  );

  assert.deepEqual(
    linkedReloginMethods(makeAccount({ loaded: true, sc_connected: false, providers: [] })),
    [],
  );
});

test('ReloginCard shows unavailable fallback instead of SoundCloud when native account has no enabled providers', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(
    store,
    'auth.account',
    makeAccount({ loaded: true, sc_connected: false, providers: [] }),
  );
  setSlice(store, 'ui.chat_relogin', makeRelogin({ phase: 'idle' }));

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'unbound' }));
  assert.ok(!html.includes('Confirm with SoundCloud'));
  assert.ok(html.includes('Try again'));
});

test('ReloginCard shows spinner while account is unloaded', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(store, 'auth.account', makeAccount({ loaded: false }));
  setSlice(store, 'ui.chat_relogin', makeRelogin({ phase: 'idle' }));

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'unbound' }));
  assert.ok(html.includes('ch-spin'));
  assert.ok(!html.includes('Confirm with SoundCloud'));
});

test('ReloginCard renders single Google-only method with primary button', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(
    store,
    'auth.account',
    makeAccount({
      sc_connected: false,
      providers: [
        {
          provider: 'google',
          display_name: 'Loli',
          username: 'loli@gmail.com',
          linked_at: '2026-01-01',
        },
      ],
      enabled_providers: ['google', 'discord', 'telegram'],
    }),
  );
  setSlice(store, 'ui.chat_relogin', makeRelogin({ phase: 'idle' }));

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'unbound' }));
  assert.ok(html.includes('Confirm with Google'));
  assert.ok(!html.includes('Confirm with SoundCloud'));
  assert.ok(!html.includes('Confirm with Discord'));
  assert.ok(!html.includes('Confirm with Telegram'));
});

test('ReloginCard renders SC + Discord and hides unlinked Google/Telegram', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(
    store,
    'auth.account',
    makeAccount({
      sc_connected: true,
      sc_username: 'loli',
      providers: [
        { provider: 'discord', display_name: 'Loli', username: 'loli_dc', linked_at: '2026-01-01' },
      ],
      enabled_providers: ['discord', 'google', 'telegram'],
    }),
  );
  setSlice(store, 'ui.chat_relogin', makeRelogin({ phase: 'idle' }));

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'unbound' }));
  assert.ok(html.includes('Confirm with SoundCloud'));
  assert.ok(html.includes('Confirm with Discord'));
  assert.ok(!html.includes('Confirm with Google'));
  assert.ok(!html.includes('Confirm with Telegram'));
});

test('ReloginCard renders provider-specific waiting label', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(
    store,
    'auth.account',
    makeAccount({
      providers: [
        {
          provider: 'google',
          display_name: 'Loli',
          username: 'loli@gmail.com',
          linked_at: '2026-01-01',
        },
      ],
    }),
  );
  setSlice(
    store,
    'ui.chat_relogin',
    makeRelogin({
      phase: 'waiting',
      stage: null,
      provider: 'google',
      url: 'https://accounts.google.com/o/oauth2/v2/auth',
    }),
  );

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'unbound' }));
  assert.ok(html.includes('Waiting for Google authorization'));
});

test('ReloginCard maps wrong-account error and shows other linked method on failure', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { ReloginCard } = await vite.ssrLoadModule('/src/chat/ReloginCard.tsx');

  setSlice(
    store,
    'auth.account',
    makeAccount({
      sc_connected: true,
      sc_username: 'loli',
      providers: [
        { provider: 'discord', display_name: 'Loli', username: 'loli_dc', linked_at: '2026-01-01' },
      ],
      enabled_providers: ['discord', 'google'],
    }),
  );
  setSlice(
    store,
    'ui.chat_relogin',
    makeRelogin({
      phase: 'failed',
      provider: 'discord',
      error: {
        kind: 'failed',
        message: 'Sign in with the same account linked to this profile',
        retry_after_s: null,
      },
    }),
  );

  const html = renderToStaticMarkup(createElement(ReloginCard, { reason: 'bound_other' }));
  assert.ok(html.includes('Wrong account'));
  assert.ok(html.includes('Sign in with the same account linked to this profile.'));
  assert.ok(html.includes('Try again'));
  assert.ok(html.includes('Confirm with SoundCloud'));
  assert.ok(!html.includes('Confirm with Google'));
});
