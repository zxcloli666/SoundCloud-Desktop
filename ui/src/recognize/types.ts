import type {
  CaptureCaps,
  CaptureSource,
  RecognizeHistory,
  RecognizeHistoryItem,
  RecognizeMatch,
  RecognizePhase,
  RecognizeSource,
  RecognizeState,
} from '../core/gen/rpc';

export type {
  CaptureCaps,
  CaptureSource,
  RecognizeHistory,
  RecognizeHistoryItem,
  RecognizeMatch,
  RecognizePhase,
  RecognizeSource,
  RecognizeState,
};

export const RECOGNIZE_BANDS = 32;
export const RECOGNIZE_LEVEL_BYTES = (RECOGNIZE_BANDS + 1) * 4;

export type RecognizeProvider = 'soundcloud' | 'shazam';

export const DEFAULT_RECOGNIZE_STATE: RecognizeState = {
  phase: 'idle',
  source: 'system',
  elapsed_ms: 0,
  attempt: 0,
  caps: {
    mic: true,
    system_audio: true,
    system_audio_needs_permission: false,
  },
  result: null,
  error_code: null,
  error_message: null,
};

export const DEFAULT_RECOGNIZE_HISTORY: RecognizeHistory = {
  items: [],
};

export function matchUrn(match: RecognizeMatch): string | null {
  return match.track?.urn ?? null;
}

export function matchArtwork(match: RecognizeMatch): string | null {
  return match.artwork_url ?? match.track?.artwork_url ?? match.track?.user?.avatar_url ?? null;
}

export function matchProvider(match: RecognizeMatch): RecognizeProvider {
  if (match.source === 'shazam') return 'shazam';
  if (match.source === 'local' || match.source === 'hybrid') return 'soundcloud';
  return match.track ? 'soundcloud' : 'shazam';
}
