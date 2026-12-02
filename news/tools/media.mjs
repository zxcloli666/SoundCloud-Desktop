import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { imageSize, sniffImageType } from './image.mjs';
import {
  isCleanText,
  isObject,
  MEDIA_PATH,
  NEWS_LANGS,
  NEWS_LIMITS,
  NEWS_MEDIA_ROLES,
  TEXT_LIMITS,
} from './rules.mjs';

const MEDIA_KEYS = ['path', 'role', 'alt'];
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

export function validateMedia(dir, at, kind, metaMedia, mediaNames, errors, warnings, bad) {
  const maxFiles =
    kind === 'banner'
      ? NEWS_LIMITS.mediaCountBanner
      : kind === 'announce'
        ? NEWS_LIMITS.mediaCountAnnounce
        : NEWS_LIMITS.mediaCountChat;
  if (metaMedia !== undefined && !Array.isArray(metaMedia)) {
    bad('media', 'must be an array');
    return [];
  }
  const declared = metaMedia ?? [];
  if (kind === 'banner' && (declared.length > 0 || mediaNames.length > 0)) {
    errors.push(`${at}: media is not allowed on a banner`);
    return [];
  }
  if (declared.length > maxFiles) {
    bad('media', `has ${declared.length} items, max is ${maxFiles} for ${kind}`);
  }
  if (mediaNames.length > maxFiles) {
    errors.push(`${at}/media: more than ${maxFiles} files`);
  }
  const byName = new Map();
  let totalBytes = 0;
  for (const name of mediaNames) {
    const where = `${at}/media/${name}`;
    const bytes = readFileSync(join(dir, 'media', name));
    totalBytes += bytes.length;
    if (bytes.length > NEWS_LIMITS.mediaBytes) {
      errors.push(`${where}: bigger than 1 MiB`);
    } else if (bytes.length > NEWS_LIMITS.mediaWarnBytes) {
      warnings.push(`${where}: bigger than 512 KiB (${bytes.length} B)`);
    }
    const ext = name.slice(name.lastIndexOf('.') + 1);
    const expected = ext === 'jpg' ? 'jpeg' : ext;
    if (sniffImageType(bytes) !== expected) {
      errors.push(`${where}: content is not ${expected}`);
    } else {
      const dims = imageSize(bytes);
      if (!dims) {
        errors.push(`${where}: cannot read the image size`);
      } else {
        const maxSide = Math.max(dims.width, dims.height);
        if (maxSide > NEWS_LIMITS.mediaMaxSide) {
          errors.push(
            `${where}: ${dims.width}x${dims.height} is over ${NEWS_LIMITS.mediaMaxSide} px on a side`,
          );
        } else if (maxSide > NEWS_LIMITS.mediaWarnSide) {
          warnings.push(
            `${where}: ${dims.width}x${dims.height} is over ${NEWS_LIMITS.mediaWarnSide} px on a side`,
          );
        }
        byName.set(name, {
          sha256: sha256(bytes),
          size: bytes.length,
          width: dims.width,
          height: dims.height,
        });
      }
    }
  }
  if (totalBytes > NEWS_LIMITS.mediaTotalBytes) {
    errors.push(`${at}/media: more than 3 MiB in total`);
  }
  const used = new Set();
  const enriched = [];
  for (let i = 0; i < declared.length; i++) {
    const item = declared[i];
    const mbad = (field, rule) => bad(`media[${i}].${field}`, rule);
    if (!isObject(item)) {
      bad(`media[${i}]`, 'must be an object');
      continue;
    }
    for (const key of Object.keys(item)) {
      if (!MEDIA_KEYS.includes(key)) mbad(key, 'is not a known key');
    }
    if (typeof item.path !== 'string' || !MEDIA_PATH.test(item.path)) {
      mbad('path', 'must match media/<name>.<ext>');
      continue;
    }
    const name = item.path.slice(6);
    if (used.has(name)) mbad('path', `is duplicated ("${item.path}")`);
    used.add(name);
    if (!mediaNames.includes(name)) errors.push(`${at}/${item.path}: missing file`);
    if (!NEWS_MEDIA_ROLES.includes(item.role)) {
      mbad('role', `must be one of ${NEWS_MEDIA_ROLES.join(', ')}`);
    }
    let alt;
    if (item.alt !== undefined) {
      if (!isObject(item.alt)) {
        mbad('alt', 'must be an object of languages');
      } else {
        const langs = Object.keys(item.alt);
        if (langs.length < 1 || langs.length > NEWS_LANGS.length) {
          mbad('alt', `needs 1-${NEWS_LANGS.length} languages`);
        }
        for (const lang of langs) {
          if (!NEWS_LANGS.includes(lang)) mbad(`alt.${lang}`, 'is not a supported language');
          else if (!isCleanText(item.alt[lang], TEXT_LIMITS.alt)) {
            mbad(`alt.${lang}`, `must be 1-${TEXT_LIMITS.alt} plain single-line characters`);
          }
        }
        alt = Object.fromEntries(
          NEWS_LANGS.filter((lang) => lang in item.alt).map((lang) => [lang, item.alt[lang]]),
        );
      }
    }
    const info = byName.get(name);
    if (info) {
      enriched.push({
        path: item.path,
        sha256: info.sha256,
        size: info.size,
        width: info.width,
        height: info.height,
        role: item.role,
        alt,
      });
    }
  }
  for (const name of mediaNames) {
    if (!used.has(name)) errors.push(`${at}/media/${name}: not referenced in news.json`);
  }
  return enriched;
}
