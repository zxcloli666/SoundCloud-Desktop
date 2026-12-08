import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { decodeUtf8 } from './theme-meta.mjs';
import { imageSize, inspectSvg, sniffAssetType, THEME_LIMITS } from './validator.mjs';

export const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

export function loadAssets(dir, at, assetNames, used, errors, warnings) {
  if (assetNames.length > THEME_LIMITS.assetsCount) {
    errors.push(`${at}/assets: more than ${THEME_LIMITS.assetsCount} files`);
  }
  let total = 0;
  const assets = [];
  for (const name of assetNames) {
    const path = `assets/${name}`;
    const where = `${at}/${path}`;
    const bytes = readFileSync(join(dir, path));
    total += bytes.length;
    if (bytes.length > THEME_LIMITS.assetBytes) errors.push(`${where}: bigger than 1 MiB`);
    const extension = name.slice(name.lastIndexOf('.') + 1);
    const expected = extension === 'jpg' ? 'jpeg' : extension;
    if (sniffAssetType(bytes) !== expected) {
      errors.push(`${where}: content is not ${expected}`);
    } else if (expected === 'svg') {
      let svg = null;
      try {
        svg = decodeUtf8(bytes);
      } catch {
        errors.push(`${where}: is not valid UTF-8`);
      }
      const svgReport = svg === null ? { errors: [], warnings: [] } : inspectSvg(svg);
      errors.push(...svgReport.errors.map((message) => `${where}: ${message}`));
      warnings.push(...svgReport.warnings.map((message) => `${where}: svg-text ${message}`));
    } else if (expected !== 'woff2') {
      const size = imageSize(bytes);
      if (!size) {
        errors.push(`${where}: cannot read the image size`);
      } else if (Math.max(size.width, size.height) > THEME_LIMITS.assetMaxSide) {
        errors.push(
          `${where}: ${size.width}x${size.height} is over ${THEME_LIMITS.assetMaxSide} px on a side`,
        );
      }
    }
    if (!used.includes(name)) errors.push(`${where}: not used in theme.css or mini-player.json`);
    assets.push({ path, sha256: sha256(bytes), size: bytes.length });
  }
  if (total > THEME_LIMITS.assetsTotalBytes) errors.push(`${at}/assets: more than 3 MiB in total`);
  return assets;
}

export function loadMainPreview(dir, at, previewPath, errors) {
  const previewAt = `${at}/${previewPath}`;
  const previewBytes = readFileSync(join(dir, previewPath));
  const previewType = previewPath === 'preview.png' ? 'png' : 'webp';
  if (sniffAssetType(previewBytes) !== previewType) {
    errors.push(`${previewAt}: content is not ${previewType}`);
  }
  if (previewBytes.length > THEME_LIMITS.previewBytes) {
    errors.push(`${previewAt}: bigger than 256 KiB`);
  }
  const previewSize = imageSize(previewBytes);
  if (!previewSize) {
    errors.push(`${previewAt}: cannot read the image size`);
    return null;
  }
  const { width, height } = previewSize;
  const { previewMinWidth, previewMaxWidth, previewMinAspect, previewMaxAspect } = THEME_LIMITS;
  if (width < previewMinWidth || width > previewMaxWidth) {
    errors.push(`${previewAt}: width ${width} is outside ${previewMinWidth}-${previewMaxWidth}`);
  }
  const aspect = width / height;
  if (!(aspect >= previewMinAspect && aspect <= previewMaxAspect)) {
    errors.push(
      `${previewAt}: ${width}x${height} is not ${previewMinAspect}-${previewMaxAspect} wide, 16:10 fits`,
    );
  }
  return {
    path: previewPath,
    sha256: sha256(previewBytes),
    size: previewBytes.length,
    width,
    height,
  };
}
