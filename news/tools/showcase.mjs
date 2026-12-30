import { checkUnknown } from './fields.mjs';
import {
  HEX_COLOR,
  isCleanText,
  isObject,
  NEWS_LANGS,
  NEWS_SHOWCASE_ACTION_KINDS,
  NEWS_SHOWCASE_BOX_THEMES,
  NEWS_SHOWCASE_EFFECTS,
  NEWS_SHOWCASE_THEMES,
  NEWS_SHOWCASE_VISUALS,
  SHOWCASE_ROUTE,
  TEXT_LIMITS,
} from './rules.mjs';

const SHOWCASE_KEYS = ['theme', 'accent', 'bgFrom', 'bgTo', 'effect', 'visual', 'secondaryAction'];
const EFFECT_KEYS = ['kind', 'density', 'speed', 'wind', 'tint'];
const VISUAL_KEYS = ['kind', 'boxTheme', 'interactive3d'];
const ACTION_KEYS = ['kind', 'route', 'label'];

function isFiniteInRange(value, min, max) {
  return typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max;
}

function validateLabelMap(label, prefix, bad) {
  if (!isObject(label)) {
    bad(prefix, 'must be an object of languages');
    return undefined;
  }
  const langs = Object.keys(label);
  if (langs.length < 1 || langs.length > NEWS_LANGS.length) {
    bad(prefix, `needs 1-${NEWS_LANGS.length} languages`);
  }
  for (const lang of langs) {
    if (!NEWS_LANGS.includes(lang)) {
      bad(`${prefix}.${lang}`, 'is not a supported language');
    } else if (!isCleanText(label[lang], TEXT_LIMITS.label)) {
      bad(`${prefix}.${lang}`, `must be 1-${TEXT_LIMITS.label} plain characters`);
    }
  }
  return Object.fromEntries(
    NEWS_LANGS.filter((lang) => lang in label).map((lang) => [lang, label[lang]]),
  );
}

function validateEffect(effect, bad) {
  if (effect === undefined) return undefined;
  if (!isObject(effect)) {
    bad('showcase.effect', 'must be an object');
    return undefined;
  }
  checkUnknown(effect, EFFECT_KEYS, 'showcase.effect', bad);
  if (!NEWS_SHOWCASE_EFFECTS.includes(effect.kind)) {
    bad('showcase.effect.kind', `must be one of ${NEWS_SHOWCASE_EFFECTS.join(', ')}`);
  }
  if (effect.density !== undefined && !isFiniteInRange(effect.density, 0.1, 3)) {
    bad('showcase.effect.density', 'must be a number from 0.1 to 3');
  }
  if (effect.speed !== undefined && !isFiniteInRange(effect.speed, 0.1, 3)) {
    bad('showcase.effect.speed', 'must be a number from 0.1 to 3');
  }
  if (effect.wind !== undefined && !isFiniteInRange(effect.wind, -3, 3)) {
    bad('showcase.effect.wind', 'must be a number from -3 to 3');
  }
  if (effect.tint !== undefined && !(typeof effect.tint === 'string' && HEX_COLOR.test(effect.tint))) {
    bad('showcase.effect.tint', 'must be #rrggbb');
  }
  return {
    kind: effect.kind,
    density: effect.density,
    speed: effect.speed,
    wind: effect.wind,
    tint: effect.tint,
  };
}

function validateVisual(visual, bad) {
  if (visual === undefined) return undefined;
  if (!isObject(visual)) {
    bad('showcase.visual', 'must be an object');
    return undefined;
  }
  checkUnknown(visual, VISUAL_KEYS, 'showcase.visual', bad);
  if (!NEWS_SHOWCASE_VISUALS.includes(visual.kind)) {
    bad('showcase.visual.kind', `must be one of ${NEWS_SHOWCASE_VISUALS.join(', ')}`);
  }
  if (visual.boxTheme !== undefined && !NEWS_SHOWCASE_BOX_THEMES.includes(visual.boxTheme)) {
    bad('showcase.visual.boxTheme', `must be one of ${NEWS_SHOWCASE_BOX_THEMES.join(', ')}`);
  }
  if (visual.interactive3d !== undefined && typeof visual.interactive3d !== 'boolean') {
    bad('showcase.visual.interactive3d', 'must be a boolean');
  }
  return {
    kind: visual.kind,
    boxTheme: visual.boxTheme,
    interactive3d: visual.interactive3d,
  };
}

function validateSecondaryAction(action, bad) {
  if (action === undefined) return undefined;
  if (!isObject(action)) {
    bad('showcase.secondaryAction', 'must be an object');
    return undefined;
  }
  checkUnknown(action, ACTION_KEYS, 'showcase.secondaryAction', bad);
  if (!NEWS_SHOWCASE_ACTION_KINDS.includes(action.kind)) {
    bad('showcase.secondaryAction.kind', `must be one of ${NEWS_SHOWCASE_ACTION_KINDS.join(', ')}`);
  }
  if (action.kind === 'route') {
    if (typeof action.route !== 'string' || !SHOWCASE_ROUTE.test(action.route)) {
      bad('showcase.secondaryAction.route', 'must be an internal route starting with /');
    }
  } else if (action.route !== undefined) {
    bad('showcase.secondaryAction.route', 'is only allowed when kind is "route"');
  }
  const label = validateLabelMap(action.label, 'showcase.secondaryAction.label', bad);
  return {
    kind: action.kind,
    route: action.route,
    label,
  };
}

export function validateShowcase(showcase, kind, bad) {
  if (showcase === undefined) return undefined;
  if (kind === 'chat') {
    bad('showcase', 'is only allowed on announce or banner');
    return undefined;
  }
  if (!isObject(showcase)) {
    bad('showcase', 'must be an object');
    return undefined;
  }
  checkUnknown(showcase, SHOWCASE_KEYS, 'showcase', bad);
  if (showcase.theme !== undefined && !NEWS_SHOWCASE_THEMES.includes(showcase.theme)) {
    bad('showcase.theme', `must be one of ${NEWS_SHOWCASE_THEMES.join(', ')}`);
  }
  for (const key of ['accent', 'bgFrom', 'bgTo']) {
    if (
      showcase[key] !== undefined &&
      !(typeof showcase[key] === 'string' && HEX_COLOR.test(showcase[key]))
    ) {
      bad(`showcase.${key}`, 'must be #rrggbb');
    }
  }
  const effect = validateEffect(showcase.effect, bad);
  const visual = validateVisual(showcase.visual, bad);
  const secondaryAction = validateSecondaryAction(showcase.secondaryAction, bad);
  return {
    theme: showcase.theme,
    accent: showcase.accent,
    bgFrom: showcase.bgFrom,
    bgTo: showcase.bgTo,
    effect,
    visual,
    secondaryAction,
  };
}
