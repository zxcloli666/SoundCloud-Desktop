import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const ROOT = join(import.meta.dirname, '..', '..');
const UI_SRC = join(ROOT, 'ui', 'src');
const LANGS = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];

function read(rel) {
  return readFileSync(join(ROOT, rel), 'utf8');
}

function keysOf(source) {
  return [...source.matchAll(/^\s+([a-zA-Z0-9_]+):/gm)].map((m) => m[1]);
}

test('local lyrics sync locales cover all 10 languages with exact key parity and zero dashes', () => {
  const enLyrics = keysOf(read('ui/src/i18n/locales/lyrics/en.ts'));
  const enSettings = keysOf(read('ui/src/i18n/locales/settings/core/en.ts'));
  assert.ok(enLyrics.includes('lySyncDialogTitle'));
  assert.ok(enLyrics.includes('lySyncPausedLoad'));
  assert.ok(enSettings.includes('stLyricsAutoSync'));
  assert.ok(enSettings.includes('stLyricsLocalModel'));

  for (const lang of LANGS) {
    const lyricsRaw = read(`ui/src/i18n/locales/lyrics/${lang}.ts`);
    const settingsRaw = read(`ui/src/i18n/locales/settings/core/${lang}.ts`);
    const baseRaw = read(`ui/src/i18n/locales/${lang}.ts`);

    assert.deepEqual(keysOf(lyricsRaw), enLyrics, `lyrics/${lang}.ts key mismatch`);
    assert.deepEqual(keysOf(settingsRaw), enSettings, `settings/core/${lang}.ts key mismatch`);
    assert.match(baseRaw, /activityLyricsModel:/, `locales/${lang}.ts missing activityLyricsModel`);
    assert.match(baseRaw, /activityLyricsAlign:/, `locales/${lang}.ts missing activityLyricsAlign`);
    assert.doesNotMatch(lyricsRaw, /[\u2014\u2013]/, `dash in lyrics/${lang}.ts`);
    assert.doesNotMatch(settingsRaw, /[\u2014\u2013]/, `dash in settings/core/${lang}.ts`);
  }
});

test('settings search catalog and all 10 phrase banks include auto-sync and local model', () => {
  const catalog = JSON.parse(read('host/src/ui_settings/data/catalog.json'));
  const ids = new Set(catalog.entries.map((e) => e.id));
  assert.ok(ids.has('settings.lyricsAutoSync'));
  assert.ok(ids.has('settings.lyricsLocalModel'));

  for (const lang of Object.keys(catalog.texts)) {
    const texts = catalog.texts[lang];
    assert.ok(texts['settings.lyricsAutoSync'], `catalog texts.${lang} missing lyricsAutoSync`);
    assert.ok(texts['settings.lyricsLocalModel'], `catalog texts.${lang} missing lyricsLocalModel`);
    const phrases = JSON.parse(read(`host/src/ui_settings/data/phrases_${lang}.json`));
    assert.ok(
      (phrases['settings.lyricsAutoSync'] ?? []).length >= 5,
      `phrases_${lang} needs >= 5 entries for lyricsAutoSync`,
    );
    assert.ok(
      (phrases['settings.lyricsLocalModel'] ?? []).length >= 5,
      `phrases_${lang} needs >= 5 entries for lyricsLocalModel`,
    );
  }
});

test('mobile and Android hide local lyrics alignment entry points', () => {
  const alignBtn = readFileSync(join(UI_SRC, 'lyrics', 'LyricsAlignButton.tsx'), 'utf8');
  assert.match(alignBtn, /if \(mobile \|\| !caps\.lyrics_align\)/);

  const bar = readFileSync(join(UI_SRC, 'lyrics', 'LyricsBar.tsx'), 'utf8');
  assert.match(bar, /caps\.lyrics_align && !mobile/);

  const trackLyrics = readFileSync(join(UI_SRC, 'track', 'TrackLyrics.tsx'), 'utf8');
  assert.match(trackLyrics, /caps\.lyrics_align && !mobile/);

  const dialog = readFileSync(join(UI_SRC, 'lyrics', 'LyricsSyncDialog.tsx'), 'utf8');
  assert.match(dialog, /caps\.lyrics_align && !mobile/);

  const settings = readFileSync(join(UI_SRC, 'settings', 'audio', 'LyricsLocalRows.tsx'), 'utf8');
  assert.match(settings, /if \(!caps\.lyrics_align \|\| mobile\) return null/);
});

test('local lyrics sync components wire dialog, settings rows, activity, toasts, and hooks', () => {
  const alignBtn = readFileSync(join(UI_SRC, 'lyrics', 'LyricsAlignButton.tsx'), 'utf8');
  assert.match(alignBtn, /entry\.status === 'plain'/);
  assert.match(alignBtn, /!entry\.has_words/);
  assert.doesNotMatch(alignBtn, /entry\.own \|\|/);
  assert.match(alignBtn, /ui\.lyrics_sync_open/);
  assert.match(alignBtn, /lyrics-align-paused/);

  const hosts = readFileSync(join(UI_SRC, 'shell', 'DeferredShellHosts.tsx'), 'utf8');
  assert.match(hosts, /<LyricsSyncDialog\s*\/>/);

  const audio = readFileSync(join(UI_SRC, 'settings', 'audio', 'AudioSection.tsx'), 'utf8');
  assert.match(audio, /<LyricsLocalRows\s*\/>/);

  const activity = readFileSync(join(UI_SRC, 'shell', 'ActivityRows.tsx'), 'utf8');
  assert.match(activity, /case 'lyrics_model':/);
  assert.match(activity, /case 'lyrics_align':/);

  const toasts = readFileSync(join(UI_SRC, 'shell', 'toastKeys.ts'), 'utf8');
  assert.match(toasts, /'lyrics_align\.completed'/);
  assert.match(toasts, /'lyrics_align\.failed\.sign_in_required'/);
});
