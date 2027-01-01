import type { Settings, WavePreset, WaveSeedItem } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';
import { BUILT_IN_PRESETS, DEFAULT_WAVE_DRAFT, MAX_VIBE_LEN, MAX_WAVE_SEEDS } from './presets';
import { isDraftDefault } from './preview';
import type {
  BuiltInPresetId,
  CosmosStar,
  WaveAnchor,
  WaveDuration,
  WaveEra,
  WaveTuningDraft,
  WaveVersions,
  WaveVocals,
} from './types';

function clampUnit(v: number | undefined): number {
  return typeof v === 'number' && Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0.5;
}

function round3(v: number): number {
  return Number(v.toFixed(3));
}

function resolveVersions(raw: string | undefined, noRemixes?: boolean): WaveVersions {
  if (raw === 'originals' || raw === 'no_remixes') return raw;
  if (raw === 'all') return 'all';
  return noRemixes ? 'no_remixes' : 'all';
}

function resolveAnchor(raw: string | undefined): WaveAnchor {
  return raw === 'recent' || raw === 'custom' ? raw : 'library';
}

function resolveEra(raw: string | undefined): WaveEra {
  return raw === 'new' || raw === 'fresh' || raw === 'classic' ? raw : 'all';
}

function resolveDuration(raw: string | undefined): WaveDuration {
  return raw === 'short' || raw === 'medium' || raw === 'long' ? raw : 'all';
}

function resolveVocals(raw: string | undefined): WaveVocals {
  return raw === 'vocal' || raw === 'instrumental' ? raw : 'all';
}

function resolveCluster(raw: number | null | undefined): number | null {
  if (typeof raw !== 'number' || !Number.isInteger(raw)) return null;
  return raw >= 0 && raw <= 3 ? raw : null;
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
    vibe: (s?.soundwave_vibe ?? '').slice(0, MAX_VIBE_LEN),
    energy: clampUnit(s?.soundwave_energy),
    mood: clampUnit(s?.soundwave_mood),
    focus: clampUnit(s?.soundwave_focus),
    source_balance: clampUnit(s?.soundwave_source_balance),
    era: resolveEra(s?.soundwave_era),
    duration: resolveDuration(s?.soundwave_duration),
    vocals: resolveVocals(s?.soundwave_vocals),
    exclude_genres: s?.soundwave_exclude_genres ? [...s.soundwave_exclude_genres] : [],
    exclude_languages: s?.soundwave_exclude_languages ? [...s.soundwave_exclude_languages] : [],
    avoid_tracks: s?.soundwave_avoid_tracks ? [...s.soundwave_avoid_tracks] : [],
    avoid_artists: s?.soundwave_avoid_artists ? [...s.soundwave_avoid_artists] : [],
    cluster: resolveCluster(s?.soundwave_cluster),
  };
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
    vibe: preset.vibe,
    energy: preset.energy,
    mood: preset.mood,
    focus: preset.focus,
    vocals: preset.vocals,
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
    vibe: (preset.vibe ?? '').slice(0, MAX_VIBE_LEN),
    energy: clampUnit(preset.energy),
    mood: clampUnit(preset.mood),
    focus: clampUnit(preset.focus),
    source_balance: clampUnit(preset.source_balance),
    era: resolveEra(preset.era),
    duration: resolveDuration(preset.duration),
    vocals: resolveVocals(preset.vocals),
    exclude_genres: preset.exclude_genres ? [...preset.exclude_genres] : [],
    exclude_languages: preset.exclude_languages ? [...preset.exclude_languages] : [],
    avoid_tracks: preset.avoid_tracks ? [...preset.avoid_tracks] : [],
    avoid_artists: preset.avoid_artists ? [...preset.avoid_artists] : [],
    cluster: resolveCluster(preset.cluster),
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
    vibe: draft.vibe.trim().slice(0, MAX_VIBE_LEN),
    energy: draft.energy,
    mood: draft.mood,
    focus: draft.focus,
    source_balance: draft.source_balance,
    era: draft.era,
    duration: draft.duration,
    vocals: draft.vocals,
    exclude_genres: [...draft.exclude_genres],
    exclude_languages: [...draft.exclude_languages],
    avoid_tracks: [...draft.avoid_tracks],
    avoid_artists: [...draft.avoid_artists],
    cluster: draft.cluster,
  };
}

export function toPatchPayload(draft: WaveTuningDraft, presets?: WavePreset[]): Partial<Settings> {
  const patch: Partial<Settings> = {
    soundwave_discovery: round3(draft.discovery),
    soundwave_popularity: round3(draft.popularity),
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
    soundwave_vibe: draft.vibe.trim().slice(0, MAX_VIBE_LEN),
    soundwave_energy: round3(draft.energy),
    soundwave_mood: round3(draft.mood),
    soundwave_focus: round3(draft.focus),
    soundwave_source_balance: round3(draft.source_balance),
    soundwave_era: draft.era,
    soundwave_duration: draft.duration,
    soundwave_vocals: draft.vocals,
    soundwave_exclude_genres: draft.exclude_genres,
    soundwave_exclude_languages: draft.exclude_languages,
    soundwave_avoid_tracks: draft.avoid_tracks,
    soundwave_avoid_artists: draft.avoid_artists,
    soundwave_cluster: draft.cluster,
  };
  if (presets) patch.soundwave_presets = presets;
  return patch;
}

function starToSeedItem(star: CosmosStar): WaveSeedItem {
  return {
    id: star.id,
    title: star.title,
    artist: star.artist,
    artwork_url: star.artwork_url,
  };
}

export function addSeedTrack(draft: WaveTuningDraft, star: CosmosStar): WaveTuningDraft {
  if (!star.id) return draft;
  if (draft.seed_tracks.some((s) => s.id === star.id)) {
    return draft.anchor === 'custom' ? draft : { ...draft, anchor: 'custom', active_preset: null };
  }
  if (draft.seed_tracks.length + draft.seed_artists.length >= MAX_WAVE_SEEDS) return draft;
  return {
    ...draft,
    anchor: 'custom',
    seed_tracks: [...draft.seed_tracks, starToSeedItem(star)],
    avoid_tracks: draft.avoid_tracks.filter((s) => s.id !== star.id),
    active_preset: null,
  };
}

export function addAvoidTrack(draft: WaveTuningDraft, star: CosmosStar): WaveTuningDraft {
  if (!star.id) return draft;
  if (draft.avoid_tracks.some((s) => s.id === star.id)) return draft;
  if (draft.avoid_tracks.length + draft.avoid_artists.length >= MAX_WAVE_SEEDS) return draft;
  return {
    ...draft,
    avoid_tracks: [...draft.avoid_tracks, starToSeedItem(star)],
    seed_tracks: draft.seed_tracks.filter((s) => s.id !== star.id),
    active_preset: null,
  };
}
