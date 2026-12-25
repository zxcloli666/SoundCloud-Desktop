import type {
  LyricsAlignActiveJob,
  LyricsAlignError,
  LyricsAlignErrorKind,
  LyricsAlignLoad,
  LyricsAlignModelError,
  LyricsAlignModelView,
} from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

const JOB_ERROR_KEYS: Record<LyricsAlignErrorKind, MessageKey> = {
  model_missing: 'lySyncErrModelMissing',
  sign_in_required: 'lySyncErrSignIn',
  audio_unavailable: 'lySyncErrAudio',
  unsupported_audio: 'lySyncErrUnsupported',
  track_too_long: 'lySyncErrTooLong',
  no_plain_lyrics: 'lySyncErrNoPlain',
  low_confidence: 'lySyncErrLowConfidence',
  save_failed: 'lySyncErrSave',
  failed: 'lySyncFailed',
};

const MODEL_ERROR_KEYS: Record<LyricsAlignModelError, MessageKey> = {
  network: 'lySyncModelDownloadFailed',
  corrupt: 'lySyncModelCorrupt',
  io: 'lySyncModelDownloadFailed',
};

export function jobErrorKey(kind: LyricsAlignErrorKind): MessageKey {
  return JOB_ERROR_KEYS[kind] ?? 'lySyncFailed';
}

export function modelErrorKey(err: LyricsAlignModelError): MessageKey {
  return MODEL_ERROR_KEYS[err] ?? 'lySyncModelDownloadFailed';
}

export function sameAlignModel(
  a: LyricsAlignModelView | undefined,
  b: LyricsAlignModelView | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.state === b.state &&
    a.size_bytes === b.size_bytes &&
    a.done_bytes === b.done_bytes &&
    a.percent === b.percent &&
    a.error === b.error
  );
}

export function sameAlignJob(
  a: LyricsAlignActiveJob | null,
  b: LyricsAlignActiveJob | null,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.urn === b.urn && a.phase === b.phase && a.percent === b.percent && a.auto === b.auto;
}

export function sameAlignJobError(a: LyricsAlignError | null, b: LyricsAlignError | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.urn === b.urn && a.kind === b.kind;
}

export function sameAlignLoad(a: LyricsAlignLoad | null, b: LyricsAlignLoad | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.cpu_percent === b.cpu_percent && a.gpu_percent === b.gpu_percent;
}
