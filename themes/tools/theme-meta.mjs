import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  compareVersions,
  GITHUB_LOGIN,
  HEX_COLOR,
  isCleanText,
  SEMVER,
  SHA256,
  TEXT_LIMITS,
  THEME_FONTS,
  THEME_ID,
  THEME_LANGS,
  THEME_LICENSES,
  THEME_RESERVED_IDS,
  THEME_SCHEMES,
} from './validator.mjs';

const WHITE_SCHEME_APP = '8.7.0';
const THEME_KEYS = [
  '$schema',
  'id',
  'name',
  'description',
  'version',
  'author',
  'license',
  'minApp',
  'accent',
  'background',
  'font',
  'scheme',
];
const AUTHOR_KEYS = ['name', 'github'];
const REVOKED_KEYS = ['id', 'hash', 'reason'];

export const isObject = (value) =>
  typeof value === 'object' && value !== null && !Array.isArray(value);
export const isVersion = (value) => typeof value === 'string' && SEMVER.test(value);
export const decodeUtf8 = (bytes) => new TextDecoder('utf-8', { fatal: true }).decode(bytes);
const isText = (value, max) => typeof value === 'string' && isCleanText(value, max);

export function readRevoked(root) {
  try {
    const list = JSON.parse(readFileSync(join(root, 'themes', 'revoked.json'), 'utf8'));
    const valid =
      Array.isArray(list) &&
      list.every(
        (item) =>
          isObject(item) &&
          Object.keys(item).every((key) => REVOKED_KEYS.includes(key)) &&
          typeof item.id === 'string' &&
          THEME_ID.test(item.id) &&
          typeof item.hash === 'string' &&
          SHA256.test(item.hash) &&
          typeof item.reason === 'string',
      );
    return valid ? list : null;
  } catch {
    return null;
  }
}

export function loadThemeMeta(dir, folder, at, errors) {
  const bad = (field, rule) => errors.push(`${at}/theme.json: ${field} ${rule}`);
  let meta;
  try {
    meta = JSON.parse(decodeUtf8(readFileSync(join(dir, 'theme.json'))));
  } catch (error) {
    errors.push(`${at}/theme.json: cannot be read: ${error.message}`);
  }
  if (meta !== undefined && !isObject(meta)) bad('theme.json', 'must be an object');
  if (!isObject(meta)) return null;

  for (const key of Object.keys(meta)) {
    if (!THEME_KEYS.includes(key)) bad(key, 'is not a known key');
  }
  if (typeof meta.id !== 'string' || !THEME_ID.test(meta.id)) {
    bad('id', 'must be 3-32 characters of a-z, 0-9 and -');
  } else if (THEME_RESERVED_IDS.includes(meta.id)) {
    bad('id', 'is reserved');
  }
  if (meta.id !== folder) bad('id', `must equal the folder name "${folder}"`);
  if (!isText(meta.name, TEXT_LIMITS.name)) {
    bad('name', `must be 1-${TEXT_LIMITS.name} plain characters`);
  }

  const { description, author } = meta;
  if (!isObject(description)) {
    bad('description', 'must be an object of languages');
  } else {
    const langs = Object.keys(description);
    if (langs.length < 1 || langs.length > THEME_LANGS.length) {
      bad('description', `needs 1-${THEME_LANGS.length} languages`);
    }
    for (const lang of langs) {
      if (!THEME_LANGS.includes(lang)) {
        bad(`description.${lang}`, 'is not a supported language');
      } else if (!isText(description[lang], TEXT_LIMITS.description)) {
        bad(`description.${lang}`, `must be 1-${TEXT_LIMITS.description} plain characters`);
      }
    }
  }

  if (!isVersion(meta.version)) bad('version', 'must look like 1.0.0');

  if (!isObject(author)) {
    bad('author', 'must be an object with a name');
  } else {
    for (const key of Object.keys(author)) {
      if (!AUTHOR_KEYS.includes(key)) bad(`author.${key}`, 'is not a known key');
    }
    if (!isText(author.name, TEXT_LIMITS.authorName)) {
      bad('author.name', `must be 1-${TEXT_LIMITS.authorName} plain characters`);
    }
    const github = author.github;
    if (github !== undefined && !(typeof github === 'string' && GITHUB_LOGIN.test(github))) {
      bad('author.github', 'must be a GitHub login');
    }
  }

  if (!THEME_LICENSES.includes(meta.license)) {
    bad('license', `must be one of ${THEME_LICENSES.join(', ')}`);
  }
  if (meta.minApp !== undefined && !isVersion(meta.minApp)) bad('minApp', 'must look like 1.0.0');
  for (const key of ['accent', 'background']) {
    const color = meta[key];
    if (color !== undefined && !(typeof color === 'string' && HEX_COLOR.test(color))) {
      bad(key, 'must look like #1a2b3c in lowercase');
    }
  }
  if (meta.font !== undefined && !THEME_FONTS.includes(meta.font)) {
    bad('font', `must be one of ${THEME_FONTS.join(', ')}`);
  }
  if (meta.scheme !== undefined && !THEME_SCHEMES.includes(meta.scheme)) {
    bad('scheme', `must be one of ${THEME_SCHEMES.join(', ')}`);
  }
  if (
    meta.scheme === 'white' &&
    !(isVersion(meta.minApp) && compareVersions(meta.minApp, WHITE_SCHEME_APP) >= 0)
  ) {
    bad('minApp', `must be ${WHITE_SCHEME_APP} or newer for a white theme`);
  }
  if (meta.$schema !== undefined && typeof meta.$schema !== 'string') {
    bad('$schema', 'must be a string');
  }
  return meta;
}
