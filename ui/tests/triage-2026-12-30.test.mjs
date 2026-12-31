import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { createServer } from 'vite';

const UI_ROOT = join(import.meta.dirname, '..');
const ALL_LANGS = ['ar', 'de', 'en', 'es', 'fr', 'ko', 'pt', 'ru', 'tr', 'uk', 'zh'];

let vite;

before(async () => {
  vite = await createServer({
    root: UI_ROOT,
    logLevel: 'silent',
    server: { middlewareMode: true, hmr: false },
  });
});

after(async () => {
  await vite.close();
});

test('all 11 locales load cleanly with identical keys, placeholders, and zero dashes', async () => {
  const enMod = await vite.ssrLoadModule('/src/i18n/lang/en.ts');
  const en = enMod.default;
  const enKeys = Object.keys(en).sort();
  const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  const expectedNewKeys = [
    'homeNoRemixes',
    'kbEqualizer',
    'folderCreate',
    'coverViewFull',
    'coverCopyImage',
    'exportApplyEffects',
    'exportLikesBtn',
    'genreClear',
    'selExportTitle',
    'upSkipVersion',
    'stTrayLeftClick',
    'stVolumeBoost200',
    'stStarsBg',
    'stHideFlowdeckSides',
    'stQueuePanelPinned',
    'stSearchTilesLabels',
    'stMiniKaraoke',
    'stMiniHideClickBorder',
    'stLyricsVisTrapNation',
    'impTabSpotify',
    'impTabVk',
    'lyQuoteCardTitle',
    'sndTrimTitle',
    'offExportCached',
    'recUploadFile',
  ];
  for (const key of expectedNewKeys) {
    assert.ok(key in en, `missing new key ${key} in en`);
  }

  for (const lang of ALL_LANGS) {
    const mod = await vite.ssrLoadModule(`/src/i18n/lang/${lang}.ts`);
    const table = mod.default;
    assert.deepEqual(Object.keys(table).sort(), enKeys, `key parity mismatch in ${lang}`);
    for (const key of expectedNewKeys) {
      const value = table[key];
      assert.equal(typeof value, 'string', `${lang}:${key} must be string`);
      assert.ok(value.trim().length > 0, `empty value in ${lang}:${key}`);
      assert.ok(
        !value.includes('\u2013') && !value.includes('\u2014'),
        `em/en dash in ${lang}:${key}`,
      );
      assert.deepEqual(
        placeholders(value),
        placeholders(en[key]),
        `placeholder mismatch in ${lang}:${key}`,
      );
    }
  }
});

test('localHotkeys resolves defaults, supports custom overrides, and allows unbinding', async () => {
  const mod = await vite.ssrLoadModule('/src/shell/localHotkeys.ts');
  const eqDef = mod.LOCAL_HOTKEYS.find((item) => item.id === 'equalizer');
  assert.ok(eqDef, 'equalizer local hotkey definition missing');
  assert.equal(mod.resolveLocalHotkey(eqDef, undefined), 'KeyE');
  assert.equal(mod.resolveLocalHotkey(eqDef, { equalizer: 'Shift+KeyE' }), 'Shift+KeyE');
  assert.equal(mod.resolveLocalHotkey(eqDef, { equalizer: '' }), '');
  assert.equal(
    mod.matchesLocalCombo(
      { code: 'KeyE', ctrlKey: false, metaKey: false, altKey: false, shiftKey: true },
      'Shift+KeyE',
    ),
    true,
  );
  assert.equal(
    mod.matchesLocalCombo(
      { code: 'KeyE', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false },
      'Shift+KeyE',
    ),
    false,
  );
});

test('UI bug regressions stay fixed across CSS and source files', async () => {
  const linksMod = await vite.ssrLoadModule('/src/core/links.ts');
  assert.equal(linksMod.APP_LINKS.github, 'https://github.com/zxcloli666/SoundCloud-Desktop');

  const seekCss = readFileSync(join(UI_ROOT, 'src/ui/Seek.css'), 'utf8');
  assert.match(seekCss, /\.ui-seek__playhead[\s\S]*width:\s*2px/);

  const seekPaint = readFileSync(join(UI_ROOT, 'src/ui/seekPaint.ts'), 'utf8');
  assert.match(seekPaint, /playheadEl\.style\.transform\s*=\s*`translate3d/);
  assert.doesNotMatch(seekPaint, /playheadEl\.style\.left/);

  const settingsCss = readFileSync(join(UI_ROOT, 'src/settings/settings.css'), 'utf8');
  assert.match(settingsCss, /\.set-search__input[\s\S]*padding:\s*0 60px 0 34px/);

  const playerPartsCss = readFileSync(join(UI_ROOT, 'src/player/PlayerParts.css'), 'utf8');
  const deckControlsCss = readFileSync(join(UI_ROOT, 'src/home/DeckControls.css'), 'utf8');
  assert.match(playerPartsCss, /:has\(\[data-dragging="true"\]\)/);
  assert.match(deckControlsCss, /:has\(\[data-dragging="true"\]\)/);

  const commentsTsx = readFileSync(join(UI_ROOT, 'src/track/TrackComments.tsx'), 'utf8');
  const commentsCss = readFileSync(join(UI_ROOT, 'src/track/TrackComments.css'), 'utf8');
  assert.doesNotMatch(commentsTsx, /COMMENT_ROW_HEIGHT\s*=\s*104/);
  assert.doesNotMatch(commentsCss, /-webkit-line-clamp:\s*2/);

  const titlebarCss = readFileSync(join(UI_ROOT, 'src/shell/Titlebar.css'), 'utf8');
  assert.match(titlebarCss, /\.sh-win-btn[\s\S]*height:\s*100%/);
});
