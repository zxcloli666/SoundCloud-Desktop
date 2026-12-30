import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

const LOCALES = ['en', 'ru', 'tr', 'ko', 'pt', 'es', 'fr', 'uk', 'de', 'ar', 'zh'];

const STAR_CHAT_KEYS = [
  'chStarLocked',
  'chStarWelcome',
  'chStarGateTitle',
  'chStarGateDesc',
  'chStarOpen',
];

test('all 10 locales define STAR Club strings without em or en dashes', async () => {
  const vite = await createUiVite();
  try {
    for (const lang of LOCALES) {
      const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
      const dict = mod.default;
      for (const key of STAR_CHAT_KEYS) {
        const value = dict[key];
        assert.equal(typeof value, 'string', `${lang} missing ${key}`);
        assert.ok(value.length > 0, `${lang} empty ${key}`);
        assert.equal(/[\u2014\u2013]/.test(value), false, `${lang}.${key} contains dash`);
      }
    }
  } finally {
    await vite.close();
  }
});

test('convTitle always returns STAR Club for STAR_CHAT_ID', async () => {
  const vite = await createUiVite();
  try {
    const format = await vite.ssrLoadModule('/src/chat/format.ts');
    const t = (key) => `t:${key}`;
    assert.equal(
      format.convTitle({ id: format.STAR_CHAT_ID, kind: 'group', title: null }, t),
      format.STAR_CHAT_TITLE,
    );
    assert.equal(
      format.convTitle({ id: format.STAR_CHAT_ID, kind: 'group', title: 'Other' }, t),
      format.STAR_CHAT_TITLE,
    );
    assert.equal(
      format.convTitle(
        { id: '11111111-1111-7000-8000-000000000001', kind: 'group', title: null },
        t,
      ),
      't:chUntitledGroup',
    );
  } finally {
    await vite.close();
  }
});
