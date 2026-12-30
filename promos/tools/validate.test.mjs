import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { buildIndex } from './build.mjs';
import {
  PROMO_ACTIONS,
  PROMO_BOX_THEMES,
  PROMO_EFFECTS,
  PROMO_LANGS,
  PROMO_THEMES,
  PROMO_VISUALS,
  validateCampaign,
} from './validate.mjs';

const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));

test('promo.schema.json stays in sync with validate.mjs rules', () => {
  const schema = JSON.parse(readFileSync(resolve(root, 'promos/promo.schema.json'), 'utf8'));
  assert.deepEqual(schema.properties.theme.enum, PROMO_THEMES);
  assert.deepEqual(schema.properties.effect.properties.kind.enum, PROMO_EFFECTS);
  assert.deepEqual(schema.properties.visual.properties.kind.enum, PROMO_VISUALS);
  assert.deepEqual(schema.properties.visual.properties.boxTheme.enum, PROMO_BOX_THEMES);
  assert.deepEqual(schema.$defs.action.properties.kind.enum, PROMO_ACTIONS);
  assert.deepEqual(Object.keys(schema.properties.copy.properties), PROMO_LANGS);
});

test('real promos/campaigns builds a valid v1 index including ny-2027', () => {
  const index = buildIndex(root, 'deadbeef');
  assert.equal(index.version, 1);
  assert.equal(index.rev, 'deadbeef');
  assert.ok(index.campaigns.some((c) => c.id === 'ny-2027'));
  const ny = index.campaigns.find((c) => c.id === 'ny-2027');
  assert.equal(ny.window.until, '2027-01-05T20:59:59Z');
  for (const lang of ['en', 'ru', 'uk', 'de', 'fr', 'es', 'zh']) {
    assert.ok(ny.copy[lang]?.title, `missing ${lang} copy in ny-2027`);
  }
});

test('validateCampaign rejects invalid theme, window, dashes, route, and target conflict', () => {
  const errors = validateCampaign(
    {
      id: 'bad-promo',
      priority: 120,
      window: { from: '2027-02-10T00:00:00Z', until: '2027-02-01T00:00:00Z' },
      theme: 'mars',
      accent: 'red',
      effect: { kind: 'rain', density: 9 },
      visual: { kind: 'cube', boxTheme: 'lava' },
      copy: {
        en: {
          badge: 'Sale \u2014 now',
          title: 'Title',
          subtitle: 'Sub',
          primaryCta: 'Go',
        },
      },
      primaryAction: { kind: 'route', route: 'https://evil.test' },
      dismissible: true,
      target: { minAppVersion: 'bad', starOnly: true, nonStarOnly: true },
    },
    'bad-promo',
  );
  const text = errors.join('\n');
  assert.match(text, /priority must be an integer/);
  assert.match(text, /window from must be earlier than until/);
  assert.match(text, /theme must be one of/);
  assert.match(text, /accent must be #rrggbb/);
  assert.match(text, /effect\.kind must be one of/);
  assert.match(text, /effect\.density must be/);
  assert.match(text, /visual\.kind must be one of/);
  assert.match(text, /copy\.en\.badge must be/);
  assert.match(text, /primaryAction\.route must be an internal route/);
  assert.match(text, /target\.minAppVersion must be semver/);
  assert.match(text, /cannot set both starOnly and nonStarOnly/);
});
