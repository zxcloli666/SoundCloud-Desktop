import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

const WORKSPACE_ROOT = resolve(import.meta.dirname, '..', '..');
const BIN_NAME = process.platform === 'win32' ? 'scd-themes-validate.exe' : 'scd-themes-validate';
const MAX_BUFFER = 64 * 1024 * 1024;

let cachedBin = null;

function resolveBin() {
  if (cachedBin) return cachedBin;
  const fromEnv = process.env.SCD_THEMES_VALIDATOR;
  if (fromEnv && existsSync(fromEnv)) {
    cachedBin = fromEnv;
    return cachedBin;
  }
  const targetDir = process.env.CARGO_TARGET_DIR
    ? resolve(process.env.CARGO_TARGET_DIR)
    : join(WORKSPACE_ROOT, 'target');
  for (const profile of ['debug', 'release']) {
    const candidate = join(targetDir, profile, BIN_NAME);
    if (existsSync(candidate)) {
      cachedBin = candidate;
      return cachedBin;
    }
  }
  execFileSync('cargo', ['build', '-p', 'scd-themes', '--bin', 'scd-themes-validate', '--locked'], {
    cwd: WORKSPACE_ROOT,
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  cachedBin = join(targetDir, 'debug', BIN_NAME);
  return cachedBin;
}

function call(payload) {
  const out = execFileSync(resolveBin(), [], {
    input: JSON.stringify(payload),
    encoding: 'utf8',
    maxBuffer: MAX_BUFFER,
  });
  return JSON.parse(out);
}

const RULES = JSON.parse(
  execFileSync(resolveBin(), ['rules'], { encoding: 'utf8', maxBuffer: MAX_BUFFER }),
);

export const THEME_LIMITS = Object.freeze(RULES.limits);
export const MINI_PLAYER_LIMITS = Object.freeze(RULES.miniPlayer);
export const TEXT_LIMITS = Object.freeze(RULES.textLimits);
export const THEME_RESERVED_IDS = Object.freeze(RULES.reservedIds);
export const THEME_PREVIEW_PATHS = Object.freeze(RULES.previewPaths);
export const THEME_LICENSES = Object.freeze(RULES.licenses);
export const THEME_LANGS = Object.freeze(RULES.langs);
export const THEME_FONTS = Object.freeze(RULES.fonts);
export const THEME_SCHEMES = Object.freeze(RULES.schemes);

export const THEME_ID = new RegExp(RULES.patterns.themeId);
export const THEME_ASSET_NAME = new RegExp(RULES.patterns.themeAssetName);
export const SHA256 = new RegExp(RULES.patterns.sha256);
export const GIT_REV = new RegExp(RULES.patterns.gitRev);
export const SEMVER = new RegExp(RULES.patterns.semver);
export const HEX_COLOR = new RegExp(RULES.patterns.hexColor);
export const GITHUB_LOGIN = new RegExp(RULES.patterns.githubLogin);

export function compareVersions(a, b) {
  return call({ op: 'compare_versions', a, b });
}

export function isCleanText(text, max) {
  return call({ op: 'check_rule', kind: 'clean_text', value: text, max });
}

export function isThemePath(path) {
  return call({ op: 'check_rule', kind: 'theme_path', value: path });
}

export function sniffAssetType(bytes) {
  return call({ op: 'sniff_asset_type', bytes: Buffer.from(bytes).toString('base64') });
}

export function imageSize(bytes) {
  return call({ op: 'image_size', bytes: Buffer.from(bytes).toString('base64') });
}

export function inspectThemeCss(css, assets = []) {
  return call({ op: 'inspect_theme_css', css, assets });
}

export function inspectSvg(svg) {
  return call({ op: 'inspect_svg', svg });
}

export function stripRemoteCss(css) {
  return call({ op: 'strip_remote_css', css });
}

export function normalizeUrlValue(value) {
  return call({ op: 'normalize_url_value', value });
}

export function rewriteThemeAssetUrls(css, resolveUrl) {
  const names = call({ op: 'list_theme_assets', css });
  if (names.length === 0) return css;
  const map = Object.fromEntries(names.map((name) => [name, resolveUrl(name)]));
  return call({ op: 'rewrite_theme_asset_urls', css, map });
}

export function tokenize(css) {
  return call({ op: 'tokenize', css });
}

export function asciiLower(text) {
  return call({ op: 'ascii_lower', text });
}

export function resolveCustomAssets(css, base) {
  return call({ op: 'resolve_custom_assets', css, base });
}

export function parseIndex(json, appVersion) {
  return call({ op: 'parse_index', json, appVersion });
}

export function fileUrl(base, rev, id, path) {
  return call({ op: 'file_url', base, rev, id, path });
}

export function indexUrl(base) {
  return call({ op: 'index_url', base });
}

export function localName(file) {
  return call({ op: 'local_name', file });
}

export function pickDescription(description, lang) {
  return call({ op: 'pick_description', description, lang });
}

export function miniPlayerSchema() {
  return call({ op: 'mini_player_schema' });
}

export function validateMiniPlayerDir(dir) {
  return call({ op: 'validate_mini_player', dir });
}

export function validateMiniPlayerJson(json, assets = {}) {
  const encoded = Object.fromEntries(
    Object.entries(assets).map(([k, v]) => [k, Buffer.from(v).toString('base64')]),
  );
  return call({ op: 'validate_mini_player', json, assets: encoded });
}
