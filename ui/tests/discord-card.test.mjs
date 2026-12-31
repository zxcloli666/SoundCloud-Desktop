import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];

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
    urn: 'soundcloud:users:1',
    is_native: false,
    username: 'Loli',
    handle: 'loli',
    avatar_url: null,
    banner_url: null,
    sc_connected: true,
    sc_user_id: '1',
    sc_username: 'Loli',
    has_mobile_access: false,
    providers: [],
    enabled_providers: ['discord'],
    ...overrides,
  };
}

function makePayDiscord(overrides = {}) {
  return {
    linked: false,
    name: '',
    initials: '?',
    username: null,
    avatar_url: null,
    booster: false,
    star_role: false,
    command: '/sc-link',
    ...overrides,
  };
}

function makeProviderAuth(overrides = {}) {
  return {
    phase: 'idle',
    provider: null,
    mode: null,
    url: null,
    login_request_id: null,
    browser_failed: false,
    error: null,
    merge: null,
    conflict: null,
    ...overrides,
  };
}

test('all 10 locales drop /sc-link from spDiscordLinkHint and use no em/en dashes', async () => {
  for (const lang of LOCALES) {
    const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
    const hint = mod.default.spDiscordLinkHint;
    assert.equal(typeof hint, 'string', `${lang} missing spDiscordLinkHint`);
    assert.ok(hint.trim().length > 0, `${lang} empty spDiscordLinkHint`);
    assert.doesNotMatch(hint, /\/sc-link/, `${lang} still mentions /sc-link`);
    assert.equal(/[\u2014\u2013]/.test(hint), false, `${lang} contains em/en dash`);
  }
});

test('DiscordCard shows in-app connect button when unlinked and pending state while linking', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { DiscordCard } = await vite.ssrLoadModule('/src/star/ManageCards.tsx');

  setSlice(store, 'pay.discord', makePayDiscord());
  setSlice(store, 'auth.account', makeAccount());
  setSlice(store, 'login.provider', makeProviderAuth());

  const unlinkedHtml = renderToStaticMarkup(createElement(DiscordCard));
  assert.match(unlinkedHtml, /Discord not linked/);
  assert.match(
    unlinkedHtml,
    /Link Discord for STAR and Epic\/Legendary tag roles, plus Boosty sync/,
  );
  assert.match(unlinkedHtml, /data-star-act="discord-connect"/);
  assert.match(unlinkedHtml, />Connect</);
  assert.doesNotMatch(unlinkedHtml, /\/sc-link/);

  setSlice(
    store,
    'login.provider',
    makeProviderAuth({ phase: 'waiting', provider: 'discord', mode: 'link' }),
  );
  const pendingHtml = renderToStaticMarkup(createElement(DiscordCard));
  assert.match(pendingHtml, /disabled=""/);
  assert.match(pendingHtml, /Waiting for authorization\.\.\./);

  const source = readFileSync(uiPath('src/star/ManageCards.tsx'), 'utf8');
  assert.match(
    source,
    /rpc\('login\.start_provider',\s*\{\s*provider:\s*'discord',\s*mode:\s*'link'\s*\}\)/,
  );
  assert.match(source, /rpc\('auth\.account_refresh'\)/);
  assert.doesNotMatch(source, /pay\.discord_open|\/sc-link/);
});

test('DiscordCard shows linked Discord from auth.account before pay.discord syncs', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { DiscordCard } = await vite.ssrLoadModule('/src/star/ManageCards.tsx');

  setSlice(store, 'pay.discord', makePayDiscord({ linked: false }));
  setSlice(
    store,
    'auth.account',
    makeAccount({
      providers: [
        {
          provider: 'discord',
          display_name: 'Loli Namide',
          username: 'lolinamide',
          linked_at: '2026-12-27T20:00:00Z',
        },
      ],
    }),
  );
  setSlice(store, 'login.provider', makeProviderAuth());

  const html = renderToStaticMarkup(createElement(DiscordCard));
  assert.match(html, /class="sp-discord__initials">LN</);
  assert.match(html, /class="sp-discord__name">Loli Namide</);
  assert.match(html, /class="sp-discord__sub">@lolinamide</);
  assert.doesNotMatch(html, /Discord not linked/);
  assert.doesNotMatch(html, /data-star-act="discord-connect"/);
});

test('DiscordCard keeps pay.discord avatar and role chips when synced', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { DiscordCard } = await vite.ssrLoadModule('/src/star/ManageCards.tsx');

  setSlice(
    store,
    'pay.discord',
    makePayDiscord({
      linked: true,
      name: 'Synced User',
      initials: 'SU',
      username: 'synced_dc',
      avatar_url: 'https://cdn.discordapp.com/avatars/1/abc.webp',
      booster: true,
      star_role: true,
    }),
  );
  setSlice(store, 'auth.account', makeAccount());

  const html = renderToStaticMarkup(createElement(DiscordCard));
  assert.match(html, /class="sp-discord__name">Synced User</);
  assert.match(html, /class="sp-discord__sub">@synced_dc</);
  assert.match(html, /\/m\/img\//);
  assert.match(html, /Booster/);
  assert.match(html, /STAR role/);
});
