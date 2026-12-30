import { readdirSync, readFileSync } from 'node:fs';
import { basename, join } from 'node:path';

export const PROMO_THEMES = ['newyear', 'sale', 'spring', 'cyber', 'gold', 'custom'];
export const PROMO_EFFECTS = ['snow', 'confetti', 'sparks', 'petals', 'stars', 'none'];
export const PROMO_VISUALS = ['star-box-3d', 'none'];
export const PROMO_BOX_THEMES = ['newyear', 'pink_y2k', 'noir_gold', 'cyber'];
export const PROMO_ACTIONS = ['star-box', 'star-buy', 'route'];
export const PROMO_LANGS = ['en', 'ru', 'uk', 'de', 'es', 'fr', 'pt', 'tr', 'ko', 'ar', 'zh'];

export const PROMO_ID = /^[a-z0-9][a-z0-9-]{2,62}[a-z0-9]$/;
export const HEX_COLOR = /^#[0-9a-f]{6}$/;
export const UTC_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
export const SEMVER = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
export const INTERNAL_ROUTE = /^\/(?!\/)[A-Za-z0-9/_?=&-]{0,127}$/;

const TOP_KEYS = [
  '$schema',
  'id',
  'priority',
  'window',
  'theme',
  'accent',
  'bgFrom',
  'bgTo',
  'effect',
  'visual',
  'copy',
  'primaryAction',
  'secondaryAction',
  'dismissible',
  'target',
];
const UNSAFE = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\u2013\u2014]/u;
const isObj = (v) => typeof v === 'object' && v !== null && !Array.isArray(v);
const inRange = (v, min, max) => typeof v === 'number' && Number.isFinite(v) && v >= min && v <= max;

function cleanLine(text, max) {
  if (typeof text !== 'string') return false;
  const len = [...text].length;
  return len >= 1 && len <= max && text === text.trim() && !UNSAFE.test(text);
}

function parseUtcMs(text) {
  if (typeof text !== 'string' || !UTC_TIME.test(text)) return null;
  const ms = Date.parse(text);
  if (Number.isNaN(ms)) return null;
  return new Date(ms).toISOString().replace('.000Z', 'Z') === text ? ms : null;
}

function checkKeys(obj, allowed, prefix, bad) {
  for (const key of Object.keys(obj)) {
    if (!allowed.includes(key)) bad(prefix ? `${prefix}.${key}` : key, 'is not allowed');
  }
}

function validateAction(action, field, bad) {
  if (!isObj(action)) {
    bad(field, 'must be an object');
    return;
  }
  checkKeys(action, ['kind', 'route'], field, bad);
  if (!PROMO_ACTIONS.includes(action.kind)) {
    bad(`${field}.kind`, `must be one of ${PROMO_ACTIONS.join(', ')}`);
    return;
  }
  if (action.kind === 'route') {
    if (typeof action.route !== 'string' || !INTERNAL_ROUTE.test(action.route)) {
      bad(`${field}.route`, 'must be an internal route starting with /');
    }
  } else if (action.route !== undefined) {
    bad(`${field}.route`, 'is only allowed when kind is route');
  }
}

function validateCopy(copy, bad) {
  if (!isObj(copy)) {
    bad('copy', 'must be an object');
    return;
  }
  const langs = Object.keys(copy);
  if (!langs.includes('en')) bad('copy.en', 'is required');
  for (const lang of langs) {
    if (!PROMO_LANGS.includes(lang)) {
      bad(`copy.${lang}`, 'is not a supported locale');
      continue;
    }
    const entry = copy[lang];
    if (!isObj(entry)) {
      bad(`copy.${lang}`, 'must be an object');
      continue;
    }
    checkKeys(entry, ['badge', 'title', 'subtitle', 'primaryCta', 'secondaryCta'], `copy.${lang}`, bad);
    if (!cleanLine(entry.badge, 40)) bad(`copy.${lang}.badge`, 'must be 1-40 clean chars');
    if (!cleanLine(entry.title, 96)) bad(`copy.${lang}.title`, 'must be 1-96 clean chars');
    if (!cleanLine(entry.subtitle, 180)) bad(`copy.${lang}.subtitle`, 'must be 1-180 clean chars');
    if (!cleanLine(entry.primaryCta, 40)) bad(`copy.${lang}.primaryCta`, 'must be 1-40 clean chars');
    if (entry.secondaryCta !== undefined && !cleanLine(entry.secondaryCta, 40)) {
      bad(`copy.${lang}.secondaryCta`, 'must be 1-40 clean chars');
    }
  }
}

export function validateCampaign(meta, folderName) {
  const errors = [];
  const bad = (field, rule) => errors.push(`${field} ${rule}`);
  if (!isObj(meta)) return ['promo.json must be an object'];

  checkKeys(meta, TOP_KEYS, '', bad);
  if (typeof meta.id !== 'string' || !PROMO_ID.test(meta.id)) {
    bad('id', 'must be 4-64 lowercase slug chars');
  } else if (folderName && meta.id !== folderName) {
    bad('id', `must equal folder name "${folderName}"`);
  }
  if (!Number.isInteger(meta.priority) || meta.priority < 0 || meta.priority > 100) {
    bad('priority', 'must be an integer from 0 to 100');
  }
  if (!isObj(meta.window)) {
    bad('window', 'must be an object');
  } else {
    checkKeys(meta.window, ['from', 'until'], 'window', bad);
    const fromMs = parseUtcMs(meta.window.from);
    const untilMs = parseUtcMs(meta.window.until);
    if (fromMs === null) bad('window.from', 'must be RFC 3339 UTC');
    if (untilMs === null) bad('window.until', 'must be RFC 3339 UTC');
    if (fromMs !== null && untilMs !== null && fromMs >= untilMs) {
      bad('window', 'from must be earlier than until');
    }
  }
  if (!PROMO_THEMES.includes(meta.theme)) bad('theme', `must be one of ${PROMO_THEMES.join(', ')}`);
  for (const field of ['accent', 'bgFrom', 'bgTo']) {
    if (meta[field] !== undefined && (typeof meta[field] !== 'string' || !HEX_COLOR.test(meta[field]))) {
      bad(field, 'must be #rrggbb');
    }
  }
  if (!isObj(meta.effect)) {
    bad('effect', 'must be an object');
  } else {
    checkKeys(meta.effect, ['kind', 'density', 'speed', 'wind', 'tint'], 'effect', bad);
    if (!PROMO_EFFECTS.includes(meta.effect.kind)) {
      bad('effect.kind', `must be one of ${PROMO_EFFECTS.join(', ')}`);
    }
    if (meta.effect.density !== undefined && !inRange(meta.effect.density, 0.1, 3)) bad('effect.density', 'must be 0.1..3');
    if (meta.effect.speed !== undefined && !inRange(meta.effect.speed, 0.1, 3)) bad('effect.speed', 'must be 0.1..3');
    if (meta.effect.wind !== undefined && !inRange(meta.effect.wind, -3, 3)) bad('effect.wind', 'must be -3..3');
    if (meta.effect.tint !== undefined && (typeof meta.effect.tint !== 'string' || !HEX_COLOR.test(meta.effect.tint))) {
      bad('effect.tint', 'must be #rrggbb');
    }
  }
  if (!isObj(meta.visual)) {
    bad('visual', 'must be an object');
  } else {
    checkKeys(meta.visual, ['kind', 'boxTheme', 'interactive3d'], 'visual', bad);
    if (!PROMO_VISUALS.includes(meta.visual.kind)) {
      bad('visual.kind', `must be one of ${PROMO_VISUALS.join(', ')}`);
    }
    if (meta.visual.boxTheme !== undefined && !PROMO_BOX_THEMES.includes(meta.visual.boxTheme)) {
      bad('visual.boxTheme', `must be one of ${PROMO_BOX_THEMES.join(', ')}`);
    }
    if (meta.visual.interactive3d !== undefined && typeof meta.visual.interactive3d !== 'boolean') {
      bad('visual.interactive3d', 'must be a boolean');
    }
  }
  validateCopy(meta.copy, bad);
  validateAction(meta.primaryAction, 'primaryAction', bad);
  if (meta.secondaryAction !== undefined) validateAction(meta.secondaryAction, 'secondaryAction', bad);
  if (typeof meta.dismissible !== 'boolean') bad('dismissible', 'must be a boolean');
  if (meta.target !== undefined) {
    if (!isObj(meta.target)) {
      bad('target', 'must be an object');
    } else {
      checkKeys(meta.target, ['minAppVersion', 'starOnly', 'nonStarOnly'], 'target', bad);
      if (meta.target.minAppVersion !== undefined && (typeof meta.target.minAppVersion !== 'string' || !SEMVER.test(meta.target.minAppVersion))) {
        bad('target.minAppVersion', 'must be semver X.Y.Z');
      }
      if (meta.target.starOnly !== undefined && typeof meta.target.starOnly !== 'boolean') bad('target.starOnly', 'must be a boolean');
      if (meta.target.nonStarOnly !== undefined && typeof meta.target.nonStarOnly !== 'boolean') bad('target.nonStarOnly', 'must be a boolean');
      if (meta.target.starOnly === true && meta.target.nonStarOnly === true) bad('target', 'cannot set both starOnly and nonStarOnly');
    }
  }
  return errors;
}

export function listCampaignDirs(root) {
  const base = join(root, 'promos', 'campaigns');
  return readdirSync(base, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => join(base, entry.name))
    .sort();
}

export function loadCampaign(dir) {
  const folder = basename(dir);
  const file = join(dir, 'promo.json');
  let raw;
  try {
    raw = JSON.parse(readFileSync(file, 'utf8'));
  } catch (error) {
    return { campaign: null, errors: [`${folder}/promo.json: ${error.message}`] };
  }
  const errors = validateCampaign(raw, folder).map((e) => `${folder}/promo.json: ${e}`);
  if (errors.length > 0) return { campaign: null, errors };
  const campaign = { ...raw };
  delete campaign.$schema;
  return { campaign, errors: [] };
}
