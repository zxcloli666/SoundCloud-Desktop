import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';

const SRC = join(import.meta.dirname, '..', 'src');

function walk(dir, ext) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    const st = statSync(full);
    if (st.isDirectory()) out.push(...walk(full, ext));
    else if (full.endsWith(ext)) out.push(full);
  }
  return out;
}

test('chat CSS has no hardcoded visible colors or pixel backdrop-filter blurs', () => {
  const files = walk(join(SRC, 'chat'), '.css');
  assert.ok(files.length >= 30);
  for (const file of files) {
    const text = readFileSync(file, 'utf8').replace(/mask-image\s*:[^;]+;/gs, '');
    const rel = relative(SRC, file);
    for (const line of text.split('\n')) {
      assert.doesNotMatch(
        line,
        /#[0-9a-fA-F]{3,8}\b/,
        `hardcoded hex color in ${rel}: ${line.trim()}`,
      );
      assert.doesNotMatch(
        line,
        /\brgba?\(\s*\d/,
        `hardcoded rgb/rgba color in ${rel}: ${line.trim()}`,
      );
      assert.doesNotMatch(
        line,
        /backdrop-filter:\s*blur\(\d+px\)/,
        `hardcoded px backdrop-filter blur in ${rel}: ${line.trim()}`,
      );
    }
  }
});

test('Seek bars have no laggy background transition and Slider shares one CSS pct var', () => {
  const seekCss = readFileSync(join(SRC, 'ui', 'Seek.css'), 'utf8');
  assert.doesNotMatch(seekCss, /\.ui-seek__bar\s*\{[^}]*transition:\s*background/);
  assert.match(seekCss, /transform:\s*scaleX\(0\)/);

  const sliderCss = readFileSync(join(SRC, 'ui', 'Slider.css'), 'utf8');
  assert.match(sliderCss, /width:\s*var\(--ui-slider-pct/);
  assert.match(sliderCss, /left:\s*var\(--ui-slider-pct/);
  assert.match(sliderCss, /height:\s*var\(--ui-slider-pct/);
  assert.match(sliderCss, /bottom:\s*var\(--ui-slider-pct/);

  const sliderTsx = readFileSync(join(SRC, 'ui', 'Slider.tsx'), 'utf8');
  assert.match(sliderTsx, /setProperty\('--ui-slider-pct'/);
});

test('player_seek_style lives in LookCards and no unexpected Cyrillic remains outside locales', () => {
  const look = readFileSync(join(SRC, 'settings', 'appearance', 'LookCards.tsx'), 'utf8');
  assert.match(look, /PlayerSeekStyleCard/);
  assert.match(look, /stPlayerSeekStyle/);

  const registry = readFileSync(join(SRC, 'settings', 'registry.tsx'), 'utf8');
  assert.match(registry, /<PlayerSeekStyleCard\s*\/>/);

  const allowedCyrillicFiles = new Set([
    'ui/WaveFilters.tsx',
    'settings/general/GeneralCards.tsx',
    'shell/SidebarChrome.ts',
    'settings/appearance/FontCard.tsx',
    'recap/RecapStates.tsx',
    'star/tags-shop/format.ts',
    'i18n/mobileText.ts',
  ]);
  const codeFiles = [...walk(SRC, '.ts'), ...walk(SRC, '.tsx')];
  for (const file of codeFiles) {
    const rel = relative(SRC, file).replaceAll('\\', '/');
    if (rel.startsWith('i18n/locales/')) continue;
    if (allowedCyrillicFiles.has(rel)) continue;
    const text = readFileSync(file, 'utf8');
    assert.doesNotMatch(text, /[А-Яа-яЁё]/, `unexpected hardcoded Cyrillic in ${rel}`);
  }
});

test('locales and settings catalog have no old-version references, dev jargon, or catalog em-dashes', () => {
  const root = join(SRC, '..', '..');
  const localeFiles = walk(join(SRC, 'i18n', 'locales'), '.ts');
  const settingsDataFiles = walk(join(root, 'host', 'src', 'ui_settings', 'data'), '.json');
  const banned = [
    /\b(?:v|в)[6789]\b/i,
    /как в v\d/i,
    /як у v\d/i,
    /вернули как было/i,
    /повернули як було/i,
    /бэкенд не отвечает/i,
    /the backend isn't responding/i,
    /залогинен/i,
  ];
  for (const file of [...localeFiles, ...settingsDataFiles]) {
    const text = readFileSync(file, 'utf8');
    const rel = relative(root, file).replaceAll('\\', '/');
    for (const pattern of banned) {
      assert.doesNotMatch(text, pattern, `legacy or dev-jargon copy (${pattern}) in ${rel}`);
    }
  }
  const catalog = readFileSync(
    join(root, 'host', 'src', 'ui_settings', 'data', 'catalog.json'),
    'utf8',
  );
  assert.doesNotMatch(catalog, /[\u2014\u2013]/, 'em/en dash found in catalog.json');
});
