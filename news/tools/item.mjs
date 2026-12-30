import { createHash } from 'node:crypto';
import { lstatSync, readdirSync, readFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import { validateActions } from './actions.mjs';
import {
  checkUnknown,
  validateStyle,
  validateTarget,
  validateText,
  validateWindow,
} from './fields.mjs';
import { tryGit } from './git.mjs';
import { validateMedia } from './media.mjs';
import { validateShowcase } from './showcase.mjs';
import {
  canonicalJson,
  isCleanText,
  isObject,
  MEDIA_NAME,
  NEWS_ID,
  NEWS_KINDS,
  NEWS_RESERVED_IDS,
  parseUtcMs,
  SHA256,
  TEXT_LIMITS,
} from './rules.mjs';

const ITEM_KEYS = [
  '$schema',
  'id',
  'kind',
  'alsoInChat',
  'publishedAt',
  'priority',
  'window',
  'target',
  'style',
  'showcase',
  'text',
  'media',
  'actions',
];
const REVOKED_KEYS = ['id', 'hash', 'reason'];
const OS_FILES = ['.DS_Store', 'Thumbs.db', 'desktop.ini'];

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const decodeUtf8 = (bytes) => new TextDecoder('utf-8', { fatal: true }).decode(bytes);
const listFiles = (dir) =>
  readdirSync(dir)
    .filter((name) => !OS_FILES.includes(name))
    .sort();

export function listItems(root) {
  return readdirSync(join(root, 'news'), { withFileTypes: true })
    .filter((item) => item.isDirectory() && item.name !== 'tools')
    .map((item) => item.name)
    .sort();
}

export function readRevoked(root) {
  try {
    const list = JSON.parse(readFileSync(join(root, 'news', 'revoked.json'), 'utf8'));
    const valid =
      Array.isArray(list) &&
      list.every(
        (item) =>
          isObject(item) &&
          Object.keys(item).length === REVOKED_KEYS.length &&
          Object.keys(item).every((key) => REVOKED_KEYS.includes(key)) &&
          typeof item.id === 'string' &&
          NEWS_ID.test(item.id) &&
          !NEWS_RESERVED_IDS.includes(item.id) &&
          typeof item.hash === 'string' &&
          (item.hash === '*' || SHA256.test(item.hash)) &&
          isCleanText(item.reason, TEXT_LIMITS.reason),
      );
    return valid ? list : null;
  } catch {
    return null;
  }
}

export function loadItem(dir, buildRev) {
  const folder = basename(dir);
  const at = `news/${folder}`;
  const errors = [];
  const warnings = [];
  const failed = () => ({ entry: null, errors, warnings });

  const names = listFiles(dir);
  const mediaNames = [];
  for (const name of names) {
    const stat = lstatSync(join(dir, name));
    if (name === 'media' && stat.isDirectory()) {
      for (const file of listFiles(join(dir, name))) {
        const where = `${at}/media/${file}`;
        if (!lstatSync(join(dir, name, file)).isFile()) {
          errors.push(`${where}: media/ must hold only plain files`);
        } else if (!MEDIA_NAME.test(file)) {
          errors.push(`${where}: bad file name or unsupported extension`);
        } else {
          mediaNames.push(file);
        }
      }
    } else if (!stat.isFile()) {
      errors.push(`${at}/${name}: only plain files and a flat media/ are allowed`);
    } else if (name !== 'news.json') {
      errors.push(`${at}/${name}: unexpected file`);
    }
  }
  if (!names.includes('news.json')) errors.push(`${at}/news.json: missing`);
  if (errors.length > 0) return failed();

  const bad = (field, rule) => errors.push(`${at}/news.json: ${field} ${rule}`);
  const warn = (message) => warnings.push(`${at}/news.json: ${message}`);
  let meta;
  try {
    meta = JSON.parse(decodeUtf8(readFileSync(join(dir, 'news.json'))));
  } catch (error) {
    errors.push(`${at}/news.json: cannot be read: ${error.message}`);
    return failed();
  }
  if (!isObject(meta)) {
    bad('news.json', 'must be an object');
    return failed();
  }

  checkUnknown(meta, ITEM_KEYS, '', bad);
  if (meta.$schema !== undefined && typeof meta.$schema !== 'string') {
    bad('$schema', 'must be a string');
  }
  if (typeof meta.id !== 'string' || !NEWS_ID.test(meta.id)) {
    bad('id', 'must be 4-64 characters of a-z, 0-9 and -');
  } else if (NEWS_RESERVED_IDS.includes(meta.id)) {
    bad('id', 'is reserved');
  }
  if (meta.id !== folder) bad('id', `must equal the folder name "${folder}"`);
  if (!NEWS_KINDS.includes(meta.kind)) bad('kind', `must be one of ${NEWS_KINDS.join(', ')}`);
  if (meta.alsoInChat !== undefined) {
    if (typeof meta.alsoInChat !== 'boolean') bad('alsoInChat', 'must be a boolean');
    else if (meta.kind === 'chat') bad('alsoInChat', 'is only allowed on announce or banner');
  }
  if (parseUtcMs(meta.publishedAt) === null) {
    bad('publishedAt', 'must be an RFC 3339 UTC timestamp (YYYY-MM-DDTHH:MM:SSZ)');
  }
  if (
    meta.priority !== undefined &&
    !(Number.isInteger(meta.priority) && meta.priority >= 0 && meta.priority <= 100)
  ) {
    bad('priority', 'must be an integer from 0 to 100');
  }

  const window = validateWindow(meta.window, meta.kind, bad, warn);
  const target = validateTarget(meta.target, bad);
  const style = validateStyle(meta.style, meta.kind, bad);
  const showcase = validateShowcase(meta.showcase, meta.kind, bad);
  const text = validateText(meta.text, meta.kind, target?.strictLang === true, bad, warn);
  const media = validateMedia(dir, at, meta.kind, meta.media, mediaNames, errors, warnings, bad);
  const actions = validateActions(meta.actions, meta.kind, errors, at);
  if (errors.length > 0) return failed();

  const manifestForHash = { ...meta };
  delete manifestForHash.$schema;
  const mediaPairs = media
    .map((m) => [m.path, m.sha256])
    .sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  const hash = sha256(
    Buffer.from(canonicalJson({ manifest: manifestForHash, media: mediaPairs }), 'utf8'),
  );

  const root = resolve(dir, '..', '..');
  let rev;
  if (buildRev) {
    rev = tryGit(root, ['log', '-1', '--format=%H', buildRev, '--', at]) || buildRev;
    if (rev !== buildRev) {
      const tree = tryGit(root, ['rev-parse', `${buildRev}:${at}`]);
      if (!tree || tryGit(root, ['rev-parse', `${rev}:${at}`]) !== tree) rev = buildRev;
    }
  }

  const entry = {
    id: meta.id,
    rev,
    hash,
    kind: meta.kind,
    alsoInChat: meta.kind === 'chat' ? undefined : (meta.alsoInChat ?? meta.kind === 'announce'),
    publishedAt: meta.publishedAt,
    priority: meta.priority ?? 0,
    window,
    target,
    style,
    showcase,
    text,
    media,
    actions,
  };
  return { entry, errors, warnings };
}
