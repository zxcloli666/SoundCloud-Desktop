import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite, uiPath } from './harness.mjs';

const LOCALES = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];
const NEW_KEYS = [
  'accConflictClaimDesc',
  'accConflictClaimBtn',
  'accConflictSwitchDesc',
  'accConflictSwitchBtn',
  'accConflictResolving',
  'accConflictResolveErr',
  'accConflictBlockersLabel',
  'accConflictBlockerStar',
  'accConflictBlockerChats',
  'accConflictBlockerTags',
  'accConflictBlockerSoundCloud',
  'accDeleteTitle',
  'accDeleteRowDesc',
  'accDeleteBtn',
  'accDeleteModalTitle',
  'accDeleteModalDesc',
  'accDeleteConfirm',
  'accDeleteBusy',
  'accDeleteErr',
];

let vite;
let sliceVersion = 0;

before(async () => {
  vite = await createUiVite([
    {
      name: 'inline-modal-portal',
      enforce: 'pre',
      transform(code, id) {
        if (id.endsWith('/ui/Modal.tsx')) {
          return code.replace(
            "import { createPortal } from 'react-dom';",
            'const createPortal = (node) => node;',
          );
        }
        return null;
      },
    },
  ]);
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
    username: 'Guest',
    handle: null,
    avatar_url: null,
    banner_url: null,
    sc_connected: false,
    sc_user_id: null,
    sc_username: null,
    has_mobile_access: false,
    providers: [],
    enabled_providers: ['discord', 'google'],
    ...overrides,
  };
}

function makeConflictState(conflictOverrides = {}) {
  return {
    phase: 'conflict',
    provider: conflictOverrides.provider ?? 'discord',
    mode: 'link',
    url: null,
    login_request_id: 'req-123',
    browser_failed: false,
    error: null,
    merge: null,
    conflict: {
      provider: 'discord',
      existing_owner_user_id: 'u-other',
      existing_username: 'OtherUser',
      existing_avatar_url: null,
      action: 'none',
      blockers: [],
      ...conflictOverrides,
    },
  };
}

test('all 10 locales define conflict resolution and delete account keys with zero dashes', async () => {
  for (const lang of LOCALES) {
    const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
    for (const key of NEW_KEYS) {
      const value = mod.default[key];
      assert.equal(typeof value, 'string', `${lang} missing ${key}`);
      assert.ok(value.trim().length > 0, `${lang} empty ${key}`);
      assert.equal(/[\u2014\u2013]/.test(value), false, `${lang}.${key} contains dash`);
    }
  }
});

test('ProviderConflictDialog renders claim_provider, switch_to_existing, and none with blockers', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { SoundCloudMergeDialog } = await vite.ssrLoadModule(
    '/src/settings/account/SoundCloudMergeDialog.tsx',
  );

  setSlice(store, 'login.provider', makeConflictState({ action: 'claim_provider' }));
  const claimHtml = renderToStaticMarkup(createElement(SoundCloudMergeDialog));
  assert.match(claimHtml, /data-action="claim_provider"/);
  assert.match(claimHtml, /Transfer here/);
  assert.match(claimHtml, /Cancel/);
  assert.doesNotMatch(claimHtml, /provider-conflict-blockers/);

  setSlice(
    store,
    'login.provider',
    makeConflictState({ provider: 'soundcloud', action: 'switch_to_existing' }),
  );
  const switchHtml = renderToStaticMarkup(createElement(SoundCloudMergeDialog));
  assert.match(switchHtml, /data-action="switch_to_existing"/);
  assert.match(switchHtml, /Switch and attach sign-in/);
  assert.match(switchHtml, /Cancel/);
  assert.doesNotMatch(switchHtml, /provider-conflict-blockers/);

  setSlice(
    store,
    'login.provider',
    makeConflictState({
      action: 'none',
      blockers: ['star', 'chats', 'tags', 'soundcloud'],
    }),
  );
  const blockedHtml = renderToStaticMarkup(createElement(SoundCloudMergeDialog));
  assert.match(blockedHtml, /data-action="none"/);
  assert.match(blockedHtml, /provider-conflict-blockers/);
  assert.match(blockedHtml, />STAR</);
  assert.match(blockedHtml, />Chats</);
  assert.match(blockedHtml, />Tags</);
  assert.match(blockedHtml, />SoundCloud</);
  assert.match(blockedHtml, />Close</);
  assert.doesNotMatch(blockedHtml, /Transfer here|Switch and attach sign-in/);

  const source = readFileSync(uiPath('src/settings/account/ProviderConflictDialog.tsx'), 'utf8');
  assert.match(
    source,
    /rpc\('link\.resolve_provider_conflict',\s*\{\s*login_request_id:\s*requestId\s*\}\)/,
  );
});

test('DeleteAccountCard only shows for disposable native accounts and renders confirmation modal', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const { DeleteAccountCard, DeleteAccountModal } = await vite.ssrLoadModule(
    '/src/settings/account/DeleteAccountCard.tsx',
  );

  setSlice(store, 'auth.account', makeAccount({ loaded: false }));
  assert.equal(renderToStaticMarkup(createElement(DeleteAccountCard)), '');

  setSlice(store, 'auth.account', makeAccount({ is_native: false }));
  assert.equal(renderToStaticMarkup(createElement(DeleteAccountCard)), '');

  setSlice(store, 'auth.account', makeAccount({ is_native: true, sc_connected: true }));
  assert.equal(renderToStaticMarkup(createElement(DeleteAccountCard)), '');

  setSlice(store, 'auth.account', makeAccount({ is_native: true, sc_connected: false }));
  const rowHtml = renderToStaticMarkup(createElement(DeleteAccountCard));
  assert.match(rowHtml, /data-ui="delete-account-row"/);
  assert.match(rowHtml, /Delete account/);

  const modalHtml = renderToStaticMarkup(
    createElement(DeleteAccountModal, {
      open: true,
      busy: false,
      error: 'Active STAR subscription prevents deletion',
      onClose: () => {},
      onConfirm: () => {},
    }),
  );
  assert.match(modalHtml, /data-ui="delete-account-dialog"/);
  assert.match(modalHtml, /Delete account\?/);
  assert.match(modalHtml, /Google, Discord, Telegram, Apple/);
  assert.match(modalHtml, /Active STAR subscription prevents deletion/);
  assert.match(modalHtml, /Cancel/);

  const busyModalHtml = renderToStaticMarkup(
    createElement(DeleteAccountModal, {
      open: true,
      busy: true,
      error: null,
      onClose: () => {},
      onConfirm: () => {},
    }),
  );
  assert.match(busyModalHtml, /Deleting\.\.\./);

  const source = readFileSync(uiPath('src/settings/account/DeleteAccountCard.tsx'), 'utf8');
  assert.match(source, /rpc\('auth\.delete_account'\)/);
});
