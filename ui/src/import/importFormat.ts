import type {
  ImportFailureAction,
  ImportFailureCode,
  ImportKind,
  ImportStage,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

export function formatEta(ms: number): string {
  const total = Math.max(0, Math.round(ms / 1000));
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return `${minutes}:${String(seconds).padStart(2, '0')}`;
}

export function agoOf(at: number, language: string): string {
  if (!at) return '';
  const minutes = Math.round((at - Date.now()) / 60_000);
  try {
    const format = new Intl.RelativeTimeFormat(language, { numeric: 'auto' });
    if (Math.abs(minutes) < 60) return format.format(minutes, 'minute');
    const hours = Math.round(minutes / 60);
    if (Math.abs(hours) < 48) return format.format(hours, 'hour');
    return format.format(Math.round(hours / 24), 'day');
  } catch {
    return `${Math.abs(minutes)}m`;
  }
}

export const STAGE_KEY: Record<ImportStage, MessageKey> = {
  reading: 'impStepReading',
  matching: 'impStepMatching',
  review: 'impStepReview',
  saving: 'impStepSaving',
  done: 'impStepDone',
};

export const ERR_KEY: Record<ImportFailureCode, MessageKey> = {
  session_expired: 'impErrSessionExpired',
  ym_token_invalid: 'impErrYmTokenInvalid',
  ym_unavailable: 'impErrYmUnavailable',
  search_unavailable: 'impErrSearchUnavailable',
  source_unavailable: 'impErrSourceUnavailable',
  source_not_found: 'impErrSourceNotFound',
  source_unparsed: 'impErrSourceUnparsed',
  source_empty: 'impErrSourceEmpty',
  bad_link: 'impErrBadLink',
  bad_file: 'impErrBadFile',
  playlist_not_synced: 'impErrPlaylistNotSynced',
  save_failed: 'impErrSaveFailed',
  target_missing: 'impErrTargetMissing',
  no_playlist_selected: 'impErrNoPlaylistSelected',
  premium_required: 'impErrPremiumRequired',
  unknown: 'impErrUnknown',
};

const HINT_KEY: Record<ImportFailureCode, MessageKey> = {
  session_expired: 'impHintSessionExpired',
  ym_token_invalid: 'impHintYmTokenInvalid',
  ym_unavailable: 'impHintYmUnavailable',
  search_unavailable: 'impHintSearchUnavailable',
  source_unavailable: 'impHintSourceUnavailable',
  source_not_found: 'impHintSourceNotFound',
  source_unparsed: 'impHintSourceUnparsed',
  source_empty: 'impHintSourceEmpty',
  bad_link: 'impHintBadLink',
  bad_file: 'impHintBadFile',
  playlist_not_synced: 'impHintPlaylistNotSynced',
  save_failed: 'impHintSaveFailed',
  target_missing: 'impHintTargetMissing',
  no_playlist_selected: 'impHintNoPlaylistSelected',
  premium_required: 'impHintPremiumRequired',
  unknown: 'impHintUnknown',
};

export function failureHintKey(code: ImportFailureCode, kind: ImportKind | null): MessageKey {
  if (code === 'source_not_found') {
    if (kind === 'spotify') return 'impHintSourceNotFoundSpotify';
    if (kind === 'youtube') return 'impHintSourceNotFoundYoutube';
    if (kind === 'yandex') return 'impHintSourceNotFoundYandex';
  }
  return HINT_KEY[code] ?? 'impHintUnknown';
}

export const ACTION_KEY: Record<ImportFailureAction, MessageKey> = {
  retry: 'impActionRetry',
  reconnect: 'impActionReconnect',
  signin: 'impActionSignin',
  change: 'impActionChange',
};
