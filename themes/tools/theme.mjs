import { lstatSync, readdirSync, readFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import { commitTime, tryGit } from './git.mjs';
import { loadMiniPlayerExtras, MINI_PLAYER_FILES } from './mini-player.mjs';
import { loadAssets, loadMainPreview, sha256 } from './theme-media.mjs';
import { decodeUtf8, isVersion, loadThemeMeta, readRevoked } from './theme-meta.mjs';
import {
  compareVersions,
  inspectThemeCss,
  THEME_ASSET_NAME,
  THEME_LANGS,
  THEME_PREVIEW_PATHS,
} from './validator.mjs';

export { readRevoked };

const OS_FILES = ['.DS_Store', 'Thumbs.db', 'desktop.ini'];

const listFiles = (dir) =>
  readdirSync(dir)
    .filter((name) => !OS_FILES.includes(name))
    .sort();

export function listThemes(root) {
  return readdirSync(join(root, 'themes'), { withFileTypes: true })
    .filter((item) => item.isDirectory() && item.name !== 'tools')
    .map((item) => item.name)
    .sort();
}

function scanThemeDir(dir, at, errors) {
  const names = listFiles(dir);
  const previews = [];
  const assetNames = [];
  for (const name of names) {
    const stat = lstatSync(join(dir, name));
    if (name === 'assets' && stat.isDirectory()) {
      for (const asset of listFiles(join(dir, name))) {
        const where = `${at}/assets/${asset}`;
        if (!lstatSync(join(dir, name, asset)).isFile()) {
          errors.push(`${where}: assets/ must hold only plain files`);
        } else if (!THEME_ASSET_NAME.test(asset)) {
          errors.push(`${where}: bad file name`);
        } else {
          assetNames.push(asset);
        }
      }
    } else if (!stat.isFile()) {
      errors.push(`${at}/${name}: only plain files and a flat assets/ are allowed`);
    } else if (THEME_PREVIEW_PATHS.includes(name)) {
      previews.push(name);
    } else if (
      name !== 'theme.json' &&
      name !== 'theme.css' &&
      !MINI_PLAYER_FILES.includes(name)
    ) {
      errors.push(`${at}/${name}: unexpected file`);
    }
  }
  for (const required of ['theme.json', 'theme.css']) {
    if (!names.includes(required)) errors.push(`${at}/${required}: missing`);
  }
  if (previews.length !== 1) errors.push(`${at}: needs exactly one preview.webp or preview.png`);
  return { names, previews, assetNames };
}

export function loadTheme(dir, buildRev, previousEntry) {
  const folder = basename(dir);
  const at = `themes/${folder}`;
  const errors = [];
  const warnings = [];
  const failed = () => ({ entry: null, errors, warnings });

  const { names, previews, assetNames } = scanThemeDir(dir, at, errors);
  if (errors.length > 0) return failed();

  const meta = loadThemeMeta(dir, folder, at, errors);

  const cssBytes = readFileSync(join(dir, 'theme.css'));
  const css = { path: 'theme.css', sha256: sha256(cssBytes), size: cssBytes.length };
  let cssText = null;
  try {
    cssText = decodeUtf8(cssBytes);
  } catch {
    errors.push(`${at}/theme.css: is not valid UTF-8`);
  }
  const report = cssText === null ? null : inspectThemeCss(cssText, assetNames);
  const format = (issue) =>
    `${at}/theme.css:${issue.line}:${issue.column} ${issue.code} ${issue.message}`;
  errors.push(...(report?.errors ?? []).map(format));
  warnings.push(...(report?.warnings ?? []).map(format));
  const mini = loadMiniPlayerExtras(dir, at, names);
  errors.push(...mini.errors);
  warnings.push(...mini.warnings);
  const used = [...new Set([...(report?.assets ?? []), ...mini.usedAssets])];

  const assets = loadAssets(dir, at, assetNames, used, errors, warnings);
  const preview = loadMainPreview(dir, at, previews[0], errors);
  if (errors.length > 0 || !meta || !preview) return failed();

  const files = assets.map((a) => [a.path, a.sha256]).sort((x, y) => (x[0] < y[0] ? -1 : 1));
  const key = [css.sha256, files, meta.accent ?? null, meta.background ?? null, meta.font ?? null];
  if (meta.scheme) key.push(meta.scheme);
  if (mini.miniPlayer) key.push(mini.miniPlayer.sha256);
  const hash = sha256(Buffer.from(JSON.stringify(key), 'utf8'));
  if (previousEntry && previousEntry.hash !== hash && isVersion(previousEntry.version)) {
    if (compareVersions(meta.version, previousEntry.version) <= 0) {
      errors.push(
        `${at}/theme.json: version must go up from ${previousEntry.version}, the files changed`,
      );
      return failed();
    }
  }

  const root = resolve(dir, '..', '..');
  let rev;
  if (buildRev) {
    rev = tryGit(root, ['log', '-1', '--format=%H', buildRev, '--', at]) || buildRev;
    const tree = tryGit(root, ['rev-parse', `${buildRev}:${at}`]);
    if (!tree || tryGit(root, ['rev-parse', `${rev}:${at}`]) !== tree) rev = buildRev;
  }

  const entry = {
    id: meta.id,
    rev,
    name: meta.name,
    description: Object.fromEntries(
      THEME_LANGS.filter((lang) => lang in meta.description).map((lang) => [
        lang,
        meta.description[lang],
      ]),
    ),
    version: meta.version,
    author: meta.author.github
      ? { name: meta.author.name, github: meta.author.github }
      : { name: meta.author.name },
    license: meta.license,
    minApp: meta.minApp,
    accent: meta.accent,
    background: meta.background,
    font: meta.font,
    scheme: meta.scheme,
    updated: rev ? commitTime(root, rev) : undefined,
    hash,
    size: css.size + assets.reduce((sum, asset) => sum + asset.size, 0),
    preview,
    ...(mini.miniPreview ? { miniPreview: mini.miniPreview } : {}),
    ...(mini.miniPreviewGame ? { miniPreviewGame: mini.miniPreviewGame } : {}),
    css,
    ...(mini.miniPlayer ? { miniPlayer: mini.miniPlayer } : {}),
    assets,
  };
  return { entry, errors, warnings };
}
