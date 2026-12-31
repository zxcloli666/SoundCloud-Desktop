import { useSyncExternalStore } from 'react';
import type {
  JsonValue,
  Settings,
  Track,
  WavePreset,
  WavePreviewAsk,
  WaveSeedItem,
} from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export type WaveVersions = 'all' | 'no_remixes' | 'originals';
export type WaveAnchor = 'library' | 'recent' | 'custom';

export type CosmosStar = {
  id: string;
  x: number;
  y: number;
  title: string;
  artist: string;
  artwork_url: string | null;
  familiar: boolean;
  picked: boolean;
  play_count: number;
};

export type CosmosAnchor = {
  kind: string;
  id: string;
  label: string;
  artwork_url: string | null;
};

export type WavePreviewResponse = {
  tracks?: Track[];
  stars?: CosmosStar[];
  anchors?: CosmosAnchor[];
};

export type { WavePreset, WavePreviewAsk, WaveSeedItem };

export type BuiltInPresetId = 'default' | 'discover' | 'hits' | 'underground';

export type BuiltInPreset = {
  id: BuiltInPresetId;
  labelKey: MessageKey;
  discovery: number;
  popularity: number;
  versions: WaveVersions;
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
};

export const MAX_WAVE_SEEDS = 5;

export const BUILT_IN_PRESETS: ReadonlyArray<BuiltInPreset> = [
  {
    id: 'default',
    labelKey: 'wavePresetDefault',
    discovery: 0.5,
    popularity: 0.5,
    versions: 'all',
  },
  {
    id: 'discover',
    labelKey: 'wavePresetDiscover',
    discovery: 0.85,
    popularity: 0.45,
    versions: 'all',
  },
  { id: 'hits', labelKey: 'wavePresetHits', discovery: 0.35, popularity: 0.85, versions: 'all' },
  {
    id: 'underground',
    labelKey: 'wavePresetUnderground',
    discovery: 0.75,
    popularity: 0.15,
    versions: 'originals',
  },
];

export const DEFAULT_WAVE_DRAFT: WaveTuningDraft = {
  discovery: 0.5,
  popularity: 0.5,
  versions: 'all',
  anchor: 'library',
  seed_tracks: [],
  seed_artists: [],
  languages: [],
  genres: [],
  hide_liked: false,
  hide_listened: true,
  active_preset: null,
};

function clampUnit(v: number | undefined): number {
  return typeof v === 'number' && Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0.5;
}

function resolveVersions(raw: string | undefined, noRemixes?: boolean): WaveVersions {
  if (raw === 'originals' || raw === 'no_remixes') return raw;
  if (raw === 'all') return 'all';
  return noRemixes ? 'no_remixes' : 'all';
}

function resolveAnchor(raw: string | undefined): WaveAnchor {
  if (raw === 'recent' || raw === 'custom') return raw;
  return 'library';
}

export function starTrackUrn(star: CosmosStar): string {
  return star.id.startsWith('soundcloud:tracks:') ? star.id : `soundcloud:tracks:${star.id}`;
}

export function draftFromSettings(s: Settings | undefined): WaveTuningDraft {
  return {
    discovery: clampUnit(s?.soundwave_discovery),
    popularity: clampUnit(s?.soundwave_popularity),
    versions: resolveVersions(s?.soundwave_versions, s?.soundwave_no_remixes),
    anchor: resolveAnchor(s?.soundwave_anchor),
    seed_tracks: s?.soundwave_seed_tracks ? [...s.soundwave_seed_tracks] : [],
    seed_artists: s?.soundwave_seed_artists ? [...s.soundwave_seed_artists] : [],
    languages: s?.soundwave_languages ? [...s.soundwave_languages] : [],
    genres: s?.soundwave_genres ? [...s.soundwave_genres] : [],
    hide_liked: s?.soundwave_hide_liked ?? false,
    hide_listened: s?.soundwave_hide_listened ?? true,
    active_preset: s?.soundwave_active_preset ?? null,
  };
}

export function isDraftDefault(d: WaveTuningDraft): boolean {
  return (
    Math.abs(d.discovery - 0.5) < 0.01 &&
    Math.abs(d.popularity - 0.5) < 0.01 &&
    d.versions === 'all' &&
    d.anchor === 'library' &&
    d.seed_tracks.length === 0 &&
    d.seed_artists.length === 0 &&
    d.languages.length === 0 &&
    d.genres.length === 0 &&
    !d.hide_liked &&
    d.hide_listened
  );
}

export function resolvePresetTitle(
  presetId: string | null | undefined,
  customPresets: ReadonlyArray<WavePreset>,
  t: (key: MessageKey) => string,
): string | null {
  if (!presetId || presetId === 'default') return null;
  const builtIn = BUILT_IN_PRESETS.find((p) => p.id === presetId);
  if (builtIn) return t(builtIn.labelKey);
  const custom = customPresets.find((p) => p.id === presetId);
  return custom ? custom.name : null;
}

export function applyBuiltInPreset(draft: WaveTuningDraft, id: BuiltInPresetId): WaveTuningDraft {
  if (id === 'default') return { ...DEFAULT_WAVE_DRAFT };
  const preset = BUILT_IN_PRESETS.find((p) => p.id === id);
  if (!preset) return draft;
  return {
    ...draft,
    discovery: preset.discovery,
    popularity: preset.popularity,
    versions: preset.versions,
    active_preset: preset.id,
  };
}

export function applyCustomPreset(preset: WavePreset): WaveTuningDraft {
  return {
    discovery: clampUnit(preset.discovery),
    popularity: clampUnit(preset.popularity),
    versions: resolveVersions(preset.versions),
    anchor: resolveAnchor(preset.anchor),
    seed_tracks: [...preset.seed_tracks],
    seed_artists: [...preset.seed_artists],
    languages: [...preset.languages],
    genres: [...preset.genres],
    hide_liked: preset.hide_liked,
    hide_listened: preset.hide_listened,
    active_preset: preset.id,
  };
}

export function draftToPreset(id: string, name: string, draft: WaveTuningDraft): WavePreset {
  return {
    id,
    name,
    discovery: draft.discovery,
    popularity: draft.popularity,
    versions: draft.versions,
    anchor: draft.anchor,
    seed_tracks: [...draft.seed_tracks],
    seed_artists: [...draft.seed_artists],
    languages: [...draft.languages],
    genres: [...draft.genres],
    hide_liked: draft.hide_liked,
    hide_listened: draft.hide_listened,
  };
}

export function toPatchPayload(draft: WaveTuningDraft, presets?: WavePreset[]): Partial<Settings> {
  const patch: Partial<Settings> = {
    soundwave_discovery: Number(draft.discovery.toFixed(3)),
    soundwave_popularity: Number(draft.popularity.toFixed(3)),
    soundwave_versions: draft.versions,
    soundwave_no_remixes: draft.versions !== 'all',
    soundwave_anchor: draft.anchor,
    soundwave_seed_tracks: draft.seed_tracks,
    soundwave_seed_artists: draft.seed_artists,
    soundwave_languages: draft.languages,
    soundwave_genres: draft.genres,
    soundwave_hide_liked: draft.hide_liked,
    soundwave_hide_listened: draft.hide_listened,
    soundwave_active_preset: isDraftDefault(draft) ? null : draft.active_preset,
  };
  if (presets) patch.soundwave_presets = presets;
  return patch;
}

export function toPreviewArgs(draft: WaveTuningDraft): WavePreviewAsk {
  return {
    discovery: Number(draft.discovery.toFixed(3)),
    popularity: Number(draft.popularity.toFixed(3)),
    versions: draft.versions,
    anchor: draft.anchor,
    seed_tracks: draft.anchor === 'custom' ? draft.seed_tracks.map((s) => s.id) : [],
    seed_artists: draft.anchor === 'custom' ? draft.seed_artists.map((s) => s.id) : [],
    languages: draft.languages,
    genres: draft.genres,
    hide_liked: draft.hide_liked,
    hide_listened: draft.hide_listened,
    limit: 6,
  };
}

export function normalizePreview(raw: JsonValue | null | undefined): {
  stars: CosmosStar[];
  picked: CosmosStar[];
  anchors: CosmosAnchor[];
} {
  const res = (raw && typeof raw === 'object' ? raw : null) as WavePreviewResponse | null;
  const rawTracks: Track[] = Array.isArray(res?.tracks) ? res.tracks : [];
  const trackMap = new Map<string, Track>();
  for (const tr of rawTracks) {
    trackMap.set(String(tr.id), tr);
    if (tr.urn) trackMap.set(tr.urn, tr);
  }

  const rawStars = Array.isArray(res?.stars) ? res.stars : [];
  const stars: CosmosStar[] = rawStars.map((s) => {
    const tr = trackMap.get(s.id);
    return {
      ...s,
      x: Number.isFinite(s.x) ? Math.max(-1, Math.min(1, s.x)) : 0,
      y: Number.isFinite(s.y) ? Math.max(-1, Math.min(1, s.y)) : 0,
      title: s.title || tr?.title || '',
      artist: s.artist || tr?.user.username || '',
      artwork_url: s.artwork_url ?? tr?.artwork_url ?? tr?.user.avatar_url ?? null,
      play_count: s.play_count || tr?.playback_count || 0,
    };
  });

  const pickedStars = stars.filter((s) => s.picked).slice(0, 6);
  const picked = pickedStars.length > 0 ? pickedStars : stars.slice(0, 6);
  const anchors = Array.isArray(res?.anchors) ? res.anchors : [];
  return { stars, picked, anchors };
}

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
