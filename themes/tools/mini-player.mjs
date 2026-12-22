import { MINI_PLAYER_LIMITS, validateMiniPlayerDir } from './validator.mjs';

export const MINI_PLAYER_FILES = Object.freeze([
  MINI_PLAYER_LIMITS.fileName,
  MINI_PLAYER_LIMITS.previewNormalName,
  MINI_PLAYER_LIMITS.previewGameName,
]);

export function loadMiniPlayerExtras(dir, at, names) {
  const hasAny = MINI_PLAYER_FILES.some((name) => names.includes(name));
  if (!hasAny) {
    return {
      miniPlayer: undefined,
      miniPreview: undefined,
      miniPreviewGame: undefined,
      usedAssets: [],
      errors: [],
      warnings: [],
    };
  }
  const report = validateMiniPlayerDir(dir);
  return {
    miniPlayer: report.mini_player ?? report.miniPlayer,
    miniPreview: report.mini_preview ?? report.miniPreview,
    miniPreviewGame: report.mini_preview_game ?? report.miniPreviewGame,
    usedAssets: report.assets ?? [],
    errors: (report.errors ?? []).map((msg) => `${at}/${msg}`),
    warnings: (report.warnings ?? []).map((msg) => `${at}/${msg}`),
  };
}
