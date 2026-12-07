import type { KeyboardEvent } from 'react';
import type { BackdropScene } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export function formatClockSeconds(seconds: number): string {
  const total = Math.max(0, Math.ceil(seconds));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  const pad = (v: number) => String(v).padStart(2, '0');
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(secs)}` : `${minutes}:${pad(secs)}`;
}

const PRESET_LABEL: Record<string, MessageKey> = {
  aurora: 'chBgPresetsAurora',
  vinyl: 'chBgPresetsVinyl',
  'sunset-clouds': 'chBgPresetsSunsetClouds',
  'ocean-rays': 'chBgPresetsOceanRays',
  dunes: 'chBgPresetsDunes',
  'misty-forest': 'chBgPresetsMistyForest',
  'snow-lamp': 'chBgPresetsSnowLamp',
  satin: 'chBgPresetsSatin',
  paper: 'chBgPresetsPaper',
  'peach-clouds': 'chBgPresetsPeachClouds',
  'pastel-lake': 'chBgPresetsPastelLake',
  watercolor: 'chBgPresetsWatercolor',
  'candy-sky': 'chBgPresetsCandySky',
};

export function presetLabelKey(id: string): MessageKey {
  return PRESET_LABEL[id] ?? 'chBgTitle';
}

const ERROR_KEY: Record<string, MessageKey> = {
  room_star_required: 'chBgErrorsRoomStarRequired',
  media_star_required: 'chBgErrorsMediaStarRequired',
  backdrop_star_required: 'chBgErrorsBackdropStarRequired',
  not_member: 'chBgErrorsNotMember',
  invalid: 'chBgErrorsInvalid',
  media_missing: 'chBgErrorsMediaMissing',
  stored_gone: 'chBgErrorsStoredGone',
  backdrop_cooldown: 'chBgErrorsBackdropCooldown',
  request_limit: 'chBgErrorsRequestLimit',
  quota_exceeded: 'chBgErrorsQuotaExceeded',
  media_uploads_paused: 'chBgErrorsMediaUploadsPaused',
  offline: 'chBgErrorsOffline',
  generic: 'chBgErrorsGeneric',
};

export function backdropErrorKey(code: string): MessageKey {
  return ERROR_KEY[code] ?? 'chBgErrorsGeneric';
}

export function lockedSceneKey(scene: BackdropScene): MessageKey {
  switch (scene) {
    case 'room':
      return 'chBgLockedRoom';
    case 'direct':
      return 'chBgLockedDirect';
    case 'group':
      return 'chBgLockedGroup';
    case 'self':
      return 'chBgLockedSelf';
    case 'public':
      return 'chBgLockedPublic';
  }
}

export function starCopyKeys(scene: BackdropScene): { title: MessageKey; body: MessageKey } {
  if (scene === 'room') {
    return { title: 'chBgStarRoomTitle', body: 'chBgStarRoomBody' };
  }
  if (scene === 'public') {
    return { title: 'chBgStarPublicTitle', body: 'chBgStarPublicBody' };
  }
  return { title: 'chBgStarChatTitle', body: 'chBgStarChatBody' };
}

const GRID_COLS = 4;

export function moveInGrid(event: KeyboardEvent<HTMLDivElement>): void {
  const step: Record<string, number> = {
    ArrowRight: 1,
    ArrowLeft: -1,
    ArrowDown: GRID_COLS,
    ArrowUp: -GRID_COLS,
  };
  const delta = step[event.key];
  if (delta === undefined && event.key !== 'Home' && event.key !== 'End') return;
  const tiles = Array.from(event.currentTarget.querySelectorAll<HTMLElement>('[data-tile]'));
  if (tiles.length === 0) return;
  const index = tiles.indexOf(document.activeElement as HTMLElement);
  if (index === -1) return;
  event.preventDefault();
  const next =
    event.key === 'Home'
      ? 0
      : event.key === 'End'
        ? tiles.length - 1
        : Math.max(0, Math.min(tiles.length - 1, index + (delta ?? 0)));
  tiles[next]?.focus();
}
