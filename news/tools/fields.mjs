import { inspectMarkdown } from './markdown.mjs';
import {
  compareVersions,
  HEX_COLOR,
  isCleanBody,
  isCleanText,
  isObject,
  NEWS_ACCENTS,
  NEWS_LANGS,
  NEWS_OS,
  NEWS_TONES,
  parseUtcMs,
  SEMVER,
  TEXT_LIMITS,
} from './rules.mjs';

const WINDOW_KEYS = ['from', 'until'];
const TARGET_KEYS = ['minApp', 'maxApp', 'star', 'os', 'strictLang'];
const STYLE_KEYS = ['accent', 'tone', 'dismissible'];
const TEXT_KEYS = ['title', 'summary', 'body', 'badge'];

export function checkUnknown(obj, allowed, prefix, bad) {
  for (const key of Object.keys(obj)) {
    if (!allowed.includes(key)) bad(prefix ? `${prefix}.${key}` : key, 'is not a known key');
  }
}

export function validateWindow(win, kind, bad, warn) {
  if (win === undefined) {
    if (kind === 'banner') warn('banner has no window.until');
    return undefined;
  }
  if (!isObject(win)) {
    bad('window', 'must be an object');
    return undefined;
  }
  checkUnknown(win, WINDOW_KEYS, 'window', bad);
  if (Object.keys(win).length === 0) bad('window', 'must set from, until, or both');
  const fromMs = win.from === undefined ? null : parseUtcMs(win.from);
  const untilMs = win.until === undefined ? null : parseUtcMs(win.until);
  if (win.from !== undefined && fromMs === null) {
    bad('window.from', 'must be an RFC 3339 UTC timestamp (YYYY-MM-DDTHH:MM:SSZ)');
  }
  if (win.until !== undefined && untilMs === null) {
    bad('window.until', 'must be an RFC 3339 UTC timestamp (YYYY-MM-DDTHH:MM:SSZ)');
  }
  if (fromMs !== null && untilMs !== null && fromMs >= untilMs) {
    bad('window', 'from must be earlier than until');
  }
  if (kind === 'banner' && win.until === undefined) warn('banner has no window.until');
  return { from: win.from, until: win.until };
}

export function validateTarget(target, bad) {
  if (target === undefined) return undefined;
  if (!isObject(target)) {
    bad('target', 'must be an object');
    return undefined;
  }
  checkUnknown(target, TARGET_KEYS, 'target', bad);
  const minOk =
    target.minApp === undefined || (typeof target.minApp === 'string' && SEMVER.test(target.minApp));
  const maxOk =
    target.maxApp === undefined || (typeof target.maxApp === 'string' && SEMVER.test(target.maxApp));
  if (!minOk) bad('target.minApp', 'must look like 1.0.0');
  if (!maxOk) bad('target.maxApp', 'must look like 1.0.0');
  if (
    target.minApp !== undefined &&
    target.maxApp !== undefined &&
    minOk &&
    maxOk &&
    compareVersions(target.minApp, target.maxApp) > 0
  ) {
    bad('target', 'minApp must not be higher than maxApp');
  }
  if (target.star !== undefined && typeof target.star !== 'boolean') {
    bad('target.star', 'must be a boolean');
  }
  if (target.os !== undefined) {
    if (!Array.isArray(target.os) || target.os.length === 0) {
      bad('target.os', `must be a non-empty list of ${NEWS_OS.join(', ')}`);
    } else {
      const seen = new Set();
      for (const value of target.os) {
        if (!NEWS_OS.includes(value)) bad('target.os', `contains unknown os "${value}"`);
        else if (seen.has(value)) bad('target.os', `duplicates "${value}"`);
        else seen.add(value);
      }
    }
  }
  if (target.strictLang !== undefined && typeof target.strictLang !== 'boolean') {
    bad('target.strictLang', 'must be a boolean');
  }
  return {
    minApp: target.minApp,
    maxApp: target.maxApp,
    star: target.star,
    os: target.os,
    strictLang: target.strictLang,
  };
}

export function validateStyle(style, kind, bad) {
  if (style === undefined) return undefined;
  if (!isObject(style)) {
    bad('style', 'must be an object');
    return undefined;
  }
  checkUnknown(style, STYLE_KEYS, 'style', bad);
  if (
    style.accent !== undefined &&
    !(
      typeof style.accent === 'string' &&
      (NEWS_ACCENTS.includes(style.accent) || HEX_COLOR.test(style.accent))
    )
  ) {
    bad('style.accent', `must be one of ${NEWS_ACCENTS.join(', ')} or #rrggbb`);
  }
  if (style.tone !== undefined && !NEWS_TONES.includes(style.tone)) {
    bad('style.tone', `must be one of ${NEWS_TONES.join(', ')}`);
  }
  if (style.dismissible !== undefined) {
    if (typeof style.dismissible !== 'boolean') {
      bad('style.dismissible', 'must be a boolean');
    } else if (style.dismissible === false && kind !== 'banner') {
      bad('style.dismissible', 'can be false only on a banner');
    }
  }
  return { accent: style.accent, tone: style.tone, dismissible: style.dismissible };
}

export function validateText(text, kind, strictLang, bad, warn) {
  if (!isObject(text)) {
    bad('text', 'must be an object of languages');
    return null;
  }
  const langs = Object.keys(text);
  if (langs.length < 1 || langs.length > NEWS_LANGS.length) {
    bad('text', `needs 1-${NEWS_LANGS.length} languages`);
  }
  const bodyMax = kind === 'banner' ? TEXT_LIMITS.bannerBody : TEXT_LIMITS.body;
  const needBody = kind === 'chat' || kind === 'announce';
  const normalized = {};
  for (const lang of langs) {
    if (!NEWS_LANGS.includes(lang)) {
      bad(`text.${lang}`, 'is not a supported language');
      continue;
    }
    const entry = text[lang];
    if (!isObject(entry)) {
      bad(`text.${lang}`, 'must be an object');
      continue;
    }
    checkUnknown(entry, TEXT_KEYS, `text.${lang}`, bad);
    if (!isCleanText(entry.title, TEXT_LIMITS.title)) {
      bad(`text.${lang}.title`, `must be 1-${TEXT_LIMITS.title} plain single-line characters`);
    }
    if (entry.summary !== undefined && !isCleanText(entry.summary, TEXT_LIMITS.summary)) {
      bad(`text.${lang}.summary`, `must be 1-${TEXT_LIMITS.summary} plain single-line characters`);
    }
    if (entry.badge !== undefined && !isCleanText(entry.badge, TEXT_LIMITS.badge)) {
      bad(`text.${lang}.badge`, `must be 1-${TEXT_LIMITS.badge} plain single-line characters`);
    }
    if (entry.body === undefined) {
      if (needBody) bad(`text.${lang}.body`, `is required for ${kind}`);
    } else if (!isCleanBody(entry.body, bodyMax)) {
      bad(`text.${lang}.body`, `must be 1-${bodyMax} plain characters`);
    } else {
      for (const issue of inspectMarkdown(entry.body)) {
        bad(`text.${lang}.body`, issue);
      }
    }
  }
  if (!strictLang) {
    const missing = NEWS_LANGS.filter((lang) => !(lang in text));
    if (missing.length > 0) warn(`missing languages: ${missing.join(', ')}`);
  }
  for (const lang of NEWS_LANGS) {
    if (lang in text && isObject(text[lang])) {
      const e = text[lang];
      normalized[lang] = { title: e.title, summary: e.summary, body: e.body, badge: e.badge };
    }
  }
  return normalized;
}
