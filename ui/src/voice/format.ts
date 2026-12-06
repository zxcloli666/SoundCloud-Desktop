import { useCallback } from 'react';
import type { Failure, VoiceErrorFix, VoiceGender } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';

const STEP = 1024;

export function formatBytes(
  bytes: number,
  units: readonly [string, string, string, string],
): string {
  let value = Math.max(0, bytes);
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= STEP;
    unit++;
  }
  const digits = value >= 100 || unit === 0 ? 0 : 1;
  return `${value.toFixed(digits)} ${units[unit]}`;
}

export function useFormatBytes(): (bytes: number) => string {
  const t = useT();
  return useCallback(
    (bytes: number) =>
      formatBytes(bytes, [t('vxUnitB'), t('vxUnitKb'), t('vxUnitMb'), t('vxUnitGb')]),
    [t],
  );
}

const ERROR_KEYS: Record<string, MessageKey> = {
  mic_denied: 'vxErrMicDenied',
  mic_busy: 'vxErrMicBusy',
  mic_lost: 'vxErrMicLost',
  no_models: 'vxErrNoModels',
  model_corrupt: 'vxErrModelCorrupt',
  not_star: 'vxErrNotStar',
  network: 'vxErrNetwork',
  asr_failed: 'vxErrAsrFailed',
  tts_failed: 'vxErrTtsFailed',
  engine_missing: 'vxErrEngineMissing',
};

export function errorMessageKey(code: string, gender: VoiceGender): MessageKey {
  if (code === 'asr_failed' && gender === 'male') return 'vxErrAsrFailedMale';
  return ERROR_KEYS[code] ?? 'vxErrEngineMissing';
}

export function fixLabelKey(fix: VoiceErrorFix): MessageKey {
  switch (fix) {
    case 'privacy':
      return 'vxFixPrivacy';
    case 'download':
      return 'vxFixDownload';
    case 'retry_engine':
    case 'retry_listen':
      return 'vxFixRetry';
    case 'pick_mic':
      return 'vxFixPickMic';
    case 'pick_voice':
      return 'vxFixPickVoice';
    default:
      return 'vxFixSettings';
  }
}

export function chatFailureKey(failure: Failure | null | undefined): MessageKey {
  switch (failure) {
    case 'busy':
      return 'vxChatBusy';
    case 'down':
      return 'vxChatDown';
    case 'no_star':
      return 'vxChatNoStar';
    default:
      return 'vxChatLost';
  }
}

const TOOL_KEYS: Record<string, MessageKey> = {
  pause: 'vxToolPause',
  resume: 'vxToolResume',
  next: 'vxToolNext',
  previous: 'vxToolPrevious',
  seek: 'vxToolSeek',
  volume: 'vxToolVolume',
  like: 'vxToolLike',
  shuffle: 'vxToolShuffle',
  repeat: 'vxToolRepeat',
  speed: 'vxToolSpeed',
  undo: 'vxToolUndo',
  play_likes: 'vxToolPlayLikes',
  play_wave: 'vxToolPlayWave',
  play_similar: 'vxToolPlaySimilar',
  play: 'vxToolPlay',
  queue_add: 'vxToolQueueAdd',
  search: 'vxToolSearch',
  play_found: 'vxToolPlayFound',
  list_tracks: 'vxToolListTracks',
  play_list: 'vxToolPlayList',
  open_page: 'vxToolOpenPage',
  get_settings: 'vxToolGetSettings',
  set_setting: 'vxToolSetSetting',
  app_icon: 'vxToolAppIcon',
  lyrics: 'vxToolLyrics',
  queue_list: 'vxToolQueueList',
  queue_clear: 'vxToolQueueClear',
  add_to_playlist: 'vxToolAddToPlaylist',
  screen: 'vxToolScreen',
  press: 'vxToolPress',
  type_text: 'vxToolTypeText',
  scroll: 'vxToolScroll',
  play_screen: 'vxToolPlayScreen',
  open_item: 'vxToolOpenItem',
  sleep_timer: 'vxToolSleepTimer',
  effect: 'vxToolEffect',
  sound_window: 'vxToolSoundWindow',
  player_buttons: 'vxToolPlayerButtons',
  player_button: 'vxToolPlayerButton',
  play_station: 'vxToolPlayStation',
  dislike: 'vxToolDislike',
  superlike: 'vxToolSuperlike',
  together: 'vxToolTogether',
  open_rooms: 'vxToolOpenRooms',
  go_plus_quality: 'vxToolGoPlusQuality',
  ask_user: 'vxToolAskUser',
  talk_mode: 'vxToolTalkMode',
  remember: 'vxToolRemember',
  forget: 'vxToolForget',
  open_news: 'vxToolOpenNews',
  latest_news: 'vxToolLatestNews',
};

export function toolLabelKey(tool: string): MessageKey | null {
  return TOOL_KEYS[tool] ?? null;
}
