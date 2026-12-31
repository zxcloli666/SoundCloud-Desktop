import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

const LOCALES = ['en', 'ru', 'tr', 'ko', 'pt', 'es', 'fr', 'uk', 'de', 'ar', 'zh'];

const ACTION_KEYS = [
  'actionHistory',
  'actionHistoryEmpty',
  'actionHistoryClear',
  'actionHistoryLoadMore',
  'actionHistoryError',
  'actionHistoryJustNow',
  'actionHistoryTrackLike',
  'actionHistoryTrackUnlike',
  'actionHistoryPlaylistLike',
  'actionHistoryPlaylistUnlike',
  'actionHistoryTrackSuperlike',
  'actionHistoryTrackUnsuperlike',
  'actionHistoryTrackDislike',
  'actionHistoryTrackUndislike',
  'actionHistoryUserFollow',
  'actionHistoryUserUnfollow',
  'actionHistoryPlaylistCreate',
  'actionHistoryPlaylistEdit',
  'actionHistoryPlaylistDelete',
  'actionHistoryPlaylistTrackAdd',
  'actionHistoryPlaylistTrackRemove',
  'actionHistoryTrackDelete',
  'actionHistoryCommentPost',
  'actionHistoryCommentDelete',
  'vxToolActionHistory',
];

test('all 10 locales define action history and voice tool strings without dashes', async () => {
  const vite = await createUiVite();
  try {
    for (const lang of LOCALES) {
      const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
      const dict = mod.default;
      for (const key of ACTION_KEYS) {
        const value = dict[key];
        assert.equal(typeof value, 'string', `${lang} missing ${key}`);
        assert.ok(value.length > 0, `${lang} empty ${key}`);
        assert.equal(/[—–]/.test(value), false, `${lang}.${key} contains em/en dash`);
      }
    }
  } finally {
    await vite.close();
  }
});
