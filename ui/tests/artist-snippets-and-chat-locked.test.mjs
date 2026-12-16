import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;

before(async () => {
  vite = await createUiVite();
});

after(async () => {
  await vite.close();
});

test('all 10 locales define chat missing-key and artist snippet strings', async () => {
  const langs = ['en', 'ru', 'es', 'fr', 'pt', 'tr', 'ko', 'uk', 'de', 'ar'];
  for (const lang of langs) {
    const shellMod = await vite.ssrLoadModule(`/src/i18n/locales/chat/shell/${lang}.ts`);
    const threadMod = await vite.ssrLoadModule(`/src/i18n/locales/chat/thread/${lang}.ts`);
    const peopleMod = await vite.ssrLoadModule(`/src/i18n/locales/people/${lang}.ts`);
    const shell = Object.values(shellMod)[0];
    const thread = Object.values(threadMod)[0];
    const people = Object.values(peopleMod)[0];

    assert.equal(typeof shell.chPrevKeyUnavailable, 'string', `shell.${lang}`);
    assert.ok(shell.chPrevKeyUnavailable.trim().length > 0, `shell.${lang}`);
    assert.equal(typeof thread.chThBubKeyUnavailable, 'string', `thread.${lang}`);
    assert.ok(thread.chThBubKeyUnavailable.trim().length > 0, `thread.${lang}`);
    assert.equal(typeof people.artSnippets, 'string', `people.${lang}`);
    assert.ok(people.artSnippets.trim().length > 0, `people.${lang}`);
    assert.equal(typeof people.artNoSnippets, 'string', `people.${lang}`);
    assert.ok(people.artNoSnippets.trim().length > 0, `people.${lang}`);
  }
});

test('Bubble and ConversationRow separate unverified-device copy from missing-key copy', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { Bubble } = await vite.ssrLoadModule('/src/chat/bubbles/Bubble.tsx');
  const { ConversationRow } = await vite.ssrLoadModule('/src/chat/ConversationRow.tsx');

  store.apply({ key: 'settings.core', version: 1, value: { language: 'ru' } });
  await i18n.ensureLocale('ru');

  const lockedMsg = {
    key: 'm1',
    seq: 1,
    mine: false,
    author: 'soundcloud:users:2',
    webhook: null,
    kind: 'locked',
    first: true,
    last: true,
    parts: [],
    embeds: [],
    media: [],
    reactions: [],
    mentionsMe: false,
    at: 1_760_000_000_000,
    editedAt: null,
    expiresAt: null,
    pinned: false,
    tick: 'read',
    reply: null,
    forward: null,
  };

  store.apply({
    key: 'chat_conv:c1',
    version: 1,
    value: {
      id: 'c1',
      kind: 'dm',
      title: 'Peer',
      avatarRaw: null,
      peerUrn: 'soundcloud:users:2',
      verified: false,
      staffRole: null,
      muted: false,
      pinned: false,
      archived: false,
      unread: 0,
      mentions: 0,
      draft: false,
      ttlSec: 0,
      lastAt: 1_760_000_000_000,
      last: { kind: 'locked', mine: false, snippet: '' },
    },
  });

  store.apply({
    key: 'ui.chat_devices',
    version: 1,
    value: {
      loaded: true,
      loadFailed: false,
      devices: [],
      activeCount: 1,
      maxDevices: 5,
      young: null,
      historyLocked: { hoursLeft: 12, unlocksAt: 1_760_043_200_000 },
      alert: null,
      busyDevice: null,
      busyKind: null,
      actionError: null,
    },
  });

  const lockedBubbleHtml = renderToStaticMarkup(
    createElement(Bubble, {
      convId: 'c1',
      msg: lockedMsg,
      showSender: false,
      senderName: 'Peer',
      senderRole: null,
      onJump: () => {},
    }),
  );
  const lockedRowHtml = renderToStaticMarkup(
    createElement(ConversationRow, {
      id: 'c1',
      selected: false,
      onOpen: () => {},
      onMenu: () => {},
    }),
  );
  assert.match(lockedBubbleHtml, /Откроется после подтверждения входа/);
  assert.match(lockedRowHtml, /Откроется после подтверждения/);

  store.apply({
    key: 'ui.chat_devices',
    version: 2,
    value: {
      loaded: true,
      loadFailed: false,
      devices: [],
      activeCount: 1,
      maxDevices: 5,
      young: null,
      historyLocked: null,
      alert: null,
      busyDevice: null,
      busyKind: null,
      actionError: null,
    },
  });

  const missingKeyBubbleHtml = renderToStaticMarkup(
    createElement(Bubble, {
      convId: 'c1',
      msg: lockedMsg,
      showSender: false,
      senderName: 'Peer',
      senderRole: null,
      onJump: () => {},
    }),
  );
  const missingKeyRowHtml = renderToStaticMarkup(
    createElement(ConversationRow, {
      id: 'c1',
      selected: false,
      onOpen: () => {},
      onMenu: () => {},
    }),
  );
  assert.match(missingKeyBubbleHtml, /Ключ шифрования ещё не получен/);
  assert.match(missingKeyRowHtml, /Ожидание ключа шифрования/);
});

test('ArtistTabsPanel renders Snippets tab with sort toggle and release dates', async () => {
  const store = await vite.ssrLoadModule('/src/core/store.ts');
  const i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  const { ArtistTabsPanel } = await vite.ssrLoadModule('/src/people/ArtistTabsSection.tsx');

  store.apply({ key: 'settings.core', version: 1, value: { language: 'ru' } });
  await i18n.ensureLocale('ru');

  store.apply({
    key: 'ui.artist_tabs',
    version: 1,
    value: {
      active: 'snippets',
      tabs: [
        { id: 'tracks', count: 3 },
        { id: 'snippets', count: 2 },
      ],
      sort: 'popular',
      view: 'list',
    },
  });
  store.apply({
    key: 'ui.artist_snippets',
    version: 1,
    value: {
      id: '11',
      selectionKey: 'ui_selection:artist:11:snippets',
      sort: 'popular',
      loading: false,
      fetchingMore: false,
      more: true,
      error: null,
      totalCount: 2,
      totalDurationMs: 65_000,
      tracks: [
        {
          key: 'soundcloud:tracks:500',
          urn: 'soundcloud:tracks:500',
          title: 'Unreleased Demo',
          artist: 'Kavinsky',
          artistUrn: 'soundcloud:users:11',
          albumId: null,
          coverRaw: null,
          durationMs: 35_000,
          plays: 1200,
          likes: 90,
          genreColor: null,
          rating: null,
          hasVideo: false,
          wanted: false,
          releaseYear: 2025,
          releaseDate: '2025-04-12',
        },
        {
          key: 'soundcloud:tracks:501',
          urn: 'soundcloud:tracks:501',
          title: 'Year Only Teaser',
          artist: 'Kavinsky',
          artistUrn: 'soundcloud:users:11',
          albumId: null,
          coverRaw: null,
          durationMs: 30_000,
          plays: 800,
          likes: 40,
          genreColor: null,
          rating: null,
          hasVideo: false,
          wanted: false,
          releaseYear: 2024,
          releaseDate: null,
        },
      ],
    },
  });

  const html = renderToStaticMarkup(createElement(ArtistTabsPanel));
  assert.match(html, /Сниппеты/);
  assert.match(html, /Unreleased Demo/);
  assert.match(html, /2025/);
  assert.match(html, /Year Only Teaser/);
  assert.match(html, /2024/);
});
