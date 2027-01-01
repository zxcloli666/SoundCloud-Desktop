import type { JsonValue, Track, WavePreviewAsk } from '../../core/gen/rpc';
import { MAX_VIBE_LEN } from './presets';
import type {
  CosmosAnchor,
  CosmosCluster,
  CosmosStar,
  VibeStatus,
  WaveConstructorTab,
  WavePreviewResponse,
  WaveTuningDraft,
} from './types';

function clampCoord(v: number | null | undefined): number {
  return typeof v === 'number' && Number.isFinite(v) ? Math.max(-1, Math.min(1, v)) : 0;
}

function round3(v: number): number {
  return Number(v.toFixed(3));
}

function resolveVibeStatus(raw: string | undefined): VibeStatus {
  if (raw === 'ready' || raw === 'preparing' || raw === 'unavailable') return raw;
  return 'idle';
}

export function starTrackUrn(star: CosmosStar): string {
  return star.id.startsWith('soundcloud:tracks:') ? star.id : `soundcloud:tracks:${star.id}`;
}

export function isTabTuned(d: WaveTuningDraft, tab: WaveConstructorTab): boolean {
  if (tab === 'core') {
    return (
      Math.abs(d.discovery - 0.5) >= 0.01 ||
      Math.abs(d.popularity - 0.5) >= 0.01 ||
      Math.abs(d.focus - 0.5) >= 0.01 ||
      Math.abs(d.source_balance - 0.5) >= 0.01 ||
      d.anchor !== 'library' ||
      d.seed_tracks.length > 0 ||
      d.seed_artists.length > 0
    );
  }
  if (tab === 'sound') {
    return (
      d.vibe.trim().length > 0 ||
      Math.abs(d.energy - 0.5) >= 0.01 ||
      Math.abs(d.mood - 0.5) >= 0.01 ||
      d.vocals !== 'all'
    );
  }
  return (
    d.versions !== 'all' ||
    d.era !== 'all' ||
    d.duration !== 'all' ||
    d.languages.length > 0 ||
    d.genres.length > 0 ||
    d.exclude_languages.length > 0 ||
    d.exclude_genres.length > 0 ||
    d.avoid_tracks.length > 0 ||
    d.avoid_artists.length > 0 ||
    d.hide_liked ||
    !d.hide_listened
  );
}

export function isDraftDefault(d: WaveTuningDraft): boolean {
  return (
    !isTabTuned(d, 'core') &&
    !isTabTuned(d, 'sound') &&
    !isTabTuned(d, 'filters') &&
    d.cluster === null
  );
}

export function toPreviewArgs(draft: WaveTuningDraft): WavePreviewAsk {
  const args: WavePreviewAsk = {
    discovery: round3(draft.discovery),
    popularity: round3(draft.popularity),
    versions: draft.versions,
    anchor: draft.anchor,
    seed_tracks: draft.anchor === 'custom' ? draft.seed_tracks.map((s) => s.id) : [],
    seed_artists: draft.anchor === 'custom' ? draft.seed_artists.map((s) => s.id) : [],
    languages: draft.languages,
    genres: draft.genres,
    hide_liked: draft.hide_liked,
    hide_listened: draft.hide_listened,
    vibe: draft.vibe.trim().slice(0, MAX_VIBE_LEN),
    energy: round3(draft.energy),
    mood: round3(draft.mood),
    focus: round3(draft.focus),
    source_balance: round3(draft.source_balance),
    era: draft.era,
    duration: draft.duration,
    vocals: draft.vocals,
    exclude_genres: draft.exclude_genres,
    exclude_languages: draft.exclude_languages,
    avoid_tracks: draft.avoid_tracks.map((s) => s.id),
    avoid_artists: draft.avoid_artists.map((s) => s.id),
    limit: 6,
  };
  if (draft.cluster !== null) {
    args.cluster = draft.cluster;
  } else {
    args.clear_cluster = true;
  }
  return args;
}

export type NormalizedWavePreview = {
  stars: CosmosStar[];
  picked: CosmosStar[];
  anchors: CosmosAnchor[];
  avoidAnchors: CosmosAnchor[];
  clusters: CosmosCluster[];
  vibeStatus: VibeStatus;
};

export function normalizePreview(raw: JsonValue | null | undefined): NormalizedWavePreview {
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
      x: clampCoord(s.x),
      y: clampCoord(s.y),
      title: s.title || tr?.title || '',
      artist: s.artist || tr?.user.username || '',
      artwork_url: s.artwork_url ?? tr?.artwork_url ?? tr?.user.avatar_url ?? null,
      play_count: s.play_count || tr?.playback_count || 0,
    };
  });

  const pickedStars = stars.filter((s) => s.picked).slice(0, 6);
  const picked = pickedStars.length > 0 ? pickedStars : stars.slice(0, 6);
  const anchors = Array.isArray(res?.anchors) ? res.anchors : [];
  const avoidAnchors = Array.isArray(res?.avoid_anchors) ? res.avoid_anchors : [];
  const clusters: CosmosCluster[] = Array.isArray(res?.clusters)
    ? res.clusters.map((c) => ({
        ...c,
        x: clampCoord(c.x),
        y: clampCoord(c.y),
        share: typeof c.share === 'number' && Number.isFinite(c.share) ? Math.max(0, c.share) : 0,
        active: Boolean(c.active),
      }))
    : [];
  const vibeStatus = resolveVibeStatus(res?.vibe_status);
  return { stars, picked, anchors, avoidAnchors, clusters, vibeStatus };
}
