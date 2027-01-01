import { useSyncExternalStore } from 'react';
import type { Track, WavePreset, WavePreviewAsk, WaveSeedItem } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export type WaveVersions = 'all' | 'no_remixes' | 'originals';
export type WaveAnchor = 'library' | 'recent' | 'custom';
export type WaveEra = 'all' | 'new' | 'fresh' | 'classic';
export type WaveDuration = 'all' | 'short' | 'medium' | 'long';
export type WaveVocals = 'all' | 'vocal' | 'instrumental';
export type WaveConstructorTab = 'core' | 'sound' | 'filters';
export type VibeStatus = 'idle' | 'ready' | 'preparing' | 'unavailable';

export type CosmosStar = {
  id: string;
  x: number;
  y: number;
  title: string;
  artist: string;
  artist_id?: string | null;
  artwork_url: string | null;
  familiar: boolean;
  picked: boolean;
  play_count: number;
  cluster?: number | null;
};

export type CosmosAnchor = {
  kind: string;
  id: string;
  label: string;
  artwork_url: string | null;
  x?: number | null;
  y?: number | null;
};

export type CosmosCluster = {
  id: number;
  label: string;
  x: number;
  y: number;
  share: number;
  active: boolean;
};

export type WavePreviewResponse = {
  tracks?: Track[];
  stars?: CosmosStar[];
  anchors?: CosmosAnchor[];
  avoid_anchors?: CosmosAnchor[];
  clusters?: CosmosCluster[];
  vibe_status?: VibeStatus;
};

export type { WavePreset, WavePreviewAsk, WaveSeedItem };

export type BuiltInPresetId =
  | 'default'
  | 'discover'
  | 'hits'
  | 'underground'
  | 'night_drive'
  | 'focus';

export type BuiltInPreset = {
  id: BuiltInPresetId;
  labelKey: MessageKey;
  discovery: number;
  popularity: number;
  versions: WaveVersions;
  vibe: string;
  energy: number;
  mood: number;
  focus: number;
  vocals: WaveVocals;
};

export type VibeChipSpec = {
  id: string;
  labelKey: MessageKey;
  prompt: string;
};

export type WaveTuningDraft = {
  discovery: number;
  popularity: number;
  versions: WaveVersions;
  anchor: WaveAnchor;
  seed_tracks: WaveSeedItem[];
  seed_artists: WaveSeedItem[];
  languages: string[];
  genres: string[];
  hide_liked: boolean;
  hide_listened: boolean;
  active_preset: string | null;
  vibe: string;
  energy: number;
  mood: number;
  focus: number;
  source_balance: number;
  era: WaveEra;
  duration: WaveDuration;
  vocals: WaveVocals;
  exclude_genres: string[];
  exclude_languages: string[];
  avoid_tracks: WaveSeedItem[];
  avoid_artists: WaveSeedItem[];
  cluster: number | null;
};

let modalOpen = false;
const openListeners = new Set<() => void>();

export function openWaveConstructor() {
  if (modalOpen) return;
  modalOpen = true;
  for (const fn of openListeners) fn();
}

export function closeWaveConstructor() {
  if (!modalOpen) return;
  modalOpen = false;
  for (const fn of openListeners) fn();
}

export function useWaveConstructorOpen(): boolean {
  return useSyncExternalStore(
    (cb) => {
      openListeners.add(cb);
      return () => openListeners.delete(cb);
    },
    () => modalOpen,
    () => false,
  );
}

export {
  addAvoidTrack,
  addSeedTrack,
  applyBuiltInPreset,
  applyCustomPreset,
  draftFromSettings,
  draftToPreset,
  resolvePresetTitle,
  toPatchPayload,
} from './draft';
export {
  BUILT_IN_PRESETS,
  DEFAULT_WAVE_DRAFT,
  MAX_VIBE_LEN,
  MAX_WAVE_SEEDS,
  VIBE_CHIPS,
} from './presets';
export {
  isDraftDefault,
  isTabTuned,
  type NormalizedWavePreview,
  normalizePreview,
  starTrackUrn,
  toPreviewArgs,
} from './preview';
