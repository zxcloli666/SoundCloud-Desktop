import type { RecapSoundTwin } from '../core/gen/rpc';
import { isMobileUi } from '../core/mobile';
import type { MessageKey } from '../i18n';

export type RecapLocaleKey = MessageKey;

export function archetypeMeta(id: string): { title: MessageKey; desc: MessageKey } {
  switch (id) {
    case 'night_owl':
      return { title: 'recapArchNightOwl', desc: 'recapArchNightOwlDesc' };
    case 'dawn_chaser':
      return { title: 'recapArchDawnChaser', desc: 'recapArchDawnChaserDesc' };
    case 'deep_diver':
      return { title: 'recapArchDeepDiver', desc: 'recapArchDeepDiverDesc' };
    case 'underground_scout':
      return { title: 'recapArchUndergroundScout', desc: 'recapArchUndergroundScoutDesc' };
    case 'sonic_nomad':
      return { title: 'recapArchSonicNomad', desc: 'recapArchSonicNomadDesc' };
    case 'loop_devotee':
      return { title: 'recapArchLoopDevotee', desc: 'recapArchLoopDevoteeDesc' };
    default:
      return { title: 'recapArchPulseArchitect', desc: 'recapArchPulseArchitectDesc' };
  }
}

export function axisLabelKey(id: string): MessageKey {
  switch (id) {
    case 'energy':
      return 'recapAxisEnergy';
    case 'valence':
      return 'recapAxisValence';
    case 'tempo':
      return 'recapAxisTempo';
    case 'acoustic':
      return 'recapAxisAcoustic';
    case 'underground':
      return 'recapAxisUnderground';
    case 'loyalty':
      return 'recapAxisLoyalty';
    case 'night':
    case 'nocturnal':
      return 'recapAxisNight';
    case 'discovery':
      return 'recapAxisDiscovery';
    case 'focus':
      return 'recapAxisFocus';
    default:
      return 'recapAxisDiversity';
  }
}

export function moodLabelKey(tag: string): MessageKey {
  switch (tag) {
    case 'midnight_haze':
    case 'midnight_drive':
    case 'nocturnal':
      return 'recapMoodMidnight';
    case 'high_voltage':
    case 'electric':
    case 'peak_energy':
      return 'recapMoodElectric';
    case 'golden_drift':
    case 'warm':
    case 'daylight':
      return 'recapMoodWarm';
    case 'deep_focus':
    case 'immersive':
      return 'recapMoodDeep';
    case 'open_horizon':
    case 'discovery':
      return 'recapMoodDiscovery';
    case 'velvet_loop':
    case 'obsession':
      return 'recapMoodVelvet';
    default:
      return 'recapMoodSteady';
  }
}

export function traitLabelKey(trait: string): MessageKey {
  switch (trait) {
    case 'midnight_listener':
    case 'night_owl':
      return 'recapTraitNight';
    case 'loop_devotee':
    case 'repeat_ritual':
      return 'recapTraitLoop';
    case 'underground':
    case 'crate_digger':
      return 'recapTraitUnderground';
    case 'genre_hopper':
    case 'wide_orbit':
      return 'recapTraitExplorer';
    case 'marathon':
    case 'long_sessions':
      return 'recapTraitMarathon';
    case 'loyal':
    case 'high_completion':
      return 'recapTraitLoyal';
    case 'global':
    case 'borderless':
      return 'recapTraitGlobal';
    default:
      return 'recapTraitCurator';
  }
}

export function badgeLabelKey(id: string): MessageKey {
  switch (id) {
    case 'night_owl':
      return 'recapBadgeNightOwl';
    case 'marathon':
    case 'marathoner':
      return 'recapBadgeMarathon';
    case 'streak':
      return 'recapBadgeStreak';
    case 'underground':
      return 'recapBadgeUnderground';
    case 'desktop_crown':
    case 'crown':
      return 'recapBadgeCrown';
    case 'loyalty':
    case 'zero_skip':
      return 'recapBadgeLoyalty';
    case 'polyglot':
    case 'global':
      return 'recapBadgePolyglot';
    case 'drop_trap':
    case 'drop_hunter':
      return 'recapBadgeDropHunter';
    default:
      return 'recapBadgeExplorer';
  }
}

export function clusterLabelKey(clusterId: number): MessageKey {
  switch (clusterId % 4) {
    case 0:
      return 'recapCluster0';
    case 1:
      return 'recapCluster1';
    case 2:
      return 'recapCluster2';
    default:
      return 'recapCluster3';
  }
}

export function twinSubtitleKey(key: string): MessageKey {
  switch (key) {
    case 'twinListenerRevealed':
      return 'recapTwinSubRevealed';
    case 'twinListener':
      return 'recapTwinSubListener';
    case 'twinArtist':
    case 'sonic_explorer':
      return 'recapTwinSubExplorer';
    case 'following_twin':
    case 'followed_twin':
    case 'twinFollowing':
      return 'recapTwinSubFollow';
    default:
      return 'recapTwinSubListener';
  }
}

export function buildTwinClues(
  twin: RecapSoundTwin,
  year: number,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  limit = 5,
): string[] {
  const clues: string[] = [];
  if (twin.clue_city) clues.push(t('recapTwinClueCity', { city: twin.clue_city }));
  else if (twin.clue_country) clues.push(t('recapTwinClueCountry', { country: twin.clue_country }));
  if (twin.twin_hours && twin.twin_hours > 0) {
    clues.push(t('recapTwinClueHours', { hours: twin.twin_hours, year }));
  }
  if (twin.twin_peak_hour != null) {
    const hour = String(twin.twin_peak_hour).padStart(2, '0');
    if (twin.twin_rhythm_key === 'nightOwl') clues.push(t('recapTwinClueNightOwl', { hour }));
    else if (twin.twin_rhythm_key === 'earlyBird')
      clues.push(t('recapTwinClueEarlyBird', { hour }));
    else clues.push(t('recapTwinCluePeakHour', { hour }));
  }
  if (twin.shared_tracks_count > 0) {
    clues.push(t('recapTwinClueSharedCount', { count: twin.shared_tracks_count }));
  }
  if (twin.twin_desktop_since_year != null) {
    clues.push(t('recapTwinClueSince', { year: twin.twin_desktop_since_year }));
  }
  if (twin.twin_platform) {
    const platform =
      isMobileUi() && /^desktop$/i.test(twin.twin_platform) ? 'SoundCloud' : twin.twin_platform;
    clues.push(t('recapTwinCluePlatform', { platform }));
  }
  if (twin.shared_genre && clues.length < limit) {
    clues.push(t('recapTwinClueGenre', { genre: twin.shared_genre }));
  }
  if (twin.shared_artist_name && clues.length < limit) {
    clues.push(t('recapTwinClueArtist', { artist: twin.shared_artist_name }));
  }
  if (twin.cluster_size >= 2 && clues.length < limit) {
    clues.push(t('recapTwinClueCluster', { count: twin.cluster_size }));
  }
  return clues.slice(0, limit);
}

export function formatTopPct(pct: number): string {
  if (!Number.isFinite(pct) || pct <= 0) return '0.001';
  if (pct < 0.01) return String(Number(pct.toFixed(3)));
  if (pct < 0.1) return String(Number(pct.toFixed(2)));
  if (pct < 1) return String(Number(pct.toFixed(1)));
  return String(Math.round(pct));
}

export function formatMonthShort(lang: string, month: number): string {
  try {
    return new Intl.DateTimeFormat(lang, { month: 'short' }).format(
      new Date(Date.UTC(2026, Math.max(0, month - 1), 15)),
    );
  } catch {
    return String(month);
  }
}

export function formatMonthLong(lang: string, month: number): string {
  try {
    return new Intl.DateTimeFormat(lang, { month: 'long' }).format(
      new Date(Date.UTC(2026, Math.max(0, month - 1), 15)),
    );
  } catch {
    return String(month);
  }
}

export function formatWeekdayShort(lang: string, weekdayIndex: number): string {
  try {
    const baseMonday = new Date(Date.UTC(2026, 0, 5 + (weekdayIndex % 7)));
    return new Intl.DateTimeFormat(lang, { weekday: 'short' }).format(baseMonday);
  } catch {
    return String(weekdayIndex + 1);
  }
}

export function formatIsoDateShort(lang: string, iso: string): string {
  const parsed = Date.parse(iso.length === 10 ? `${iso}T12:00:00Z` : iso);
  if (Number.isNaN(parsed)) return iso;
  try {
    return new Intl.DateTimeFormat(lang, { day: 'numeric', month: 'short' }).format(
      new Date(parsed),
    );
  } catch {
    return iso;
  }
}

export function formatMsClock(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const min = Math.floor(totalSec / 60);
  const sec = totalSec % 60;
  return `${min}:${sec.toString().padStart(2, '0')}`;
}

export function formatDurationMinutes(minutes: number): string {
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h > 0 ? `${h}h ${m}m` : `${m}m`;
}
