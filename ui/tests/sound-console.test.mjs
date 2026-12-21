import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createUiVite } from './harness.mjs';

let vite;
let store;
let i18n;
let version = 1;

function setSlice(key, value) {
  version += 1;
  store.apply({ key, version, value });
}

before(async () => {
  vite = await createUiVite();
  store = await vite.ssrLoadModule('/src/core/store.ts');
  i18n = await vite.ssrLoadModule('/src/i18n/index.ts');
  await i18n.ensureLocale('ru');
  setSlice('settings.core', { language: 'ru' });
});

after(async () => {
  await vite.close();
});

test('RateControl renders 0.01 step slider and 6 speed preset chips with active state', async () => {
  const { RateControl } = await vite.ssrLoadModule('/src/sound/SoundPace.tsx');

  setSlice('ui.sound', {
    gains: [],
    gain_top: '+12 dB',
    gain_bottom: '-12 dB',
    preamp: '0 dB',
    fx: { reverb: '28%', room: '43%', warmth: '55%', eight_d_hz: '0.15', bass_db: '0 dB' },
    rate: {
      value: 0.75,
      text: '0.75x',
      changed: true,
      rest: 1,
      min: 0.5,
      max: 2,
      step: 0.01,
    },
    speed_presets: [
      { rate: 0.75, text: '0.75x' },
      { rate: 0.9, text: '0.9x' },
      { rate: 1, text: '1x' },
      { rate: 1.1, text: '1.1x' },
      { rate: 1.25, text: '1.25x' },
      { rate: 1.5, text: '1.5x' },
    ],
    pitch: { value: -5, text: '-5', changed: false, rest: 0, min: -12, max: 12, step: 0.5 },
    pitch_auto: true,
    sleep_minutes: [15, 30, 45, 60],
  });

  const html = renderToStaticMarkup(createElement(RateControl));
  assert.match(html, /data-ui="sound-rate-presets"/);
  assert.equal((html.match(/class="sound-rate-chip"/g) ?? []).length, 6);
  assert.match(html, /aria-pressed="true"[^>]*>0\.75x</);
  assert.match(html, /aria-pressed="false"[^>]*>1\.25x</);
});

test('EffectsManual renders reverb space presets and warmth slider', async () => {
  const { EffectsManual } = await vite.ssrLoadModule('/src/sound/EffectsManual.tsx');

  setSlice('sound.catalog', {
    effects: [],
    reverb_presets: [
      { id: 'room', reverb: 0.18, room: 0.11, warmth: 0.45 },
      { id: 'hall', reverb: 0.28, room: 0.43, warmth: 0.55 },
      { id: 'air', reverb: 0.42, room: 0.86, warmth: 0.68 },
    ],
    fx_ranges: {
      reverb: { min: 0, max: 1, step: 0.01 },
      room: { min: 0, max: 1, step: 0.01 },
      warmth: { min: 0, max: 1, step: 0.01 },
      eight_d_hz: { min: 0.05, max: 0.5, step: 0.01 },
      bass_db: { min: 0, max: 12, step: 0.5 },
    },
    eq: {
      bands: [],
      gain: { min: -12, max: 12, step: 0.5 },
      preamp: { min: -12, max: 12, step: 0.5 },
      name_max: 32,
      custom_limit: 12,
      curve_width: 100,
      curve_height: 100,
    },
  });
  setSlice('sound.effects', {
    enabled: true,
    preset: 'custom',
    active: 'custom',
    locked: false,
    reverb: 0.28,
    room: 0.43,
    warmth: 0.55,
    eight_d: false,
    eight_d_hz: 0.15,
    bass_db: 0,
  });

  const html = renderToStaticMarkup(createElement(EffectsManual, { locked: false }));
  assert.match(html, /data-ui="sound-reverb-presets"/);
  assert.match(html, />Комната</);
  assert.match(html, /is-active"[^>]*>Зал</);
  assert.match(html, />Воздух</);
  assert.match(html, />Теплота</);
  assert.match(html, />55%</);

  const lockedHtml = renderToStaticMarkup(createElement(EffectsManual, { locked: true }));
  assert.match(lockedHtml, /data-ui="sound-reverb-presets" data-locked="true"/);
});
