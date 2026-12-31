import { useSlice } from '../../core';
import type { Settings } from '../../core/gen/rpc';
import { draftFromSettings, type WavePreset, type WaveTuningDraft } from './types';

export type WaveSettingsSlice = {
  draft: WaveTuningDraft;
  presets: ReadonlyArray<WavePreset>;
  sig: string;
};

const EMPTY_PRESETS: ReadonlyArray<WavePreset> = [];

function selectWaveSettings(s: Settings | undefined): WaveSettingsSlice {
  const draft = draftFromSettings(s);
  const presets = s?.soundwave_presets ?? EMPTY_PRESETS;
  const sig = JSON.stringify([
    draft.discovery,
    draft.popularity,
    draft.versions,
    draft.anchor,
    draft.seed_tracks,
    draft.seed_artists,
    draft.languages,
    draft.genres,
    draft.hide_liked,
    draft.hide_listened,
    draft.active_preset,
    draft.vibe,
    draft.energy,
    draft.mood,
    draft.focus,
    draft.source_balance,
    draft.era,
    draft.duration,
    draft.vocals,
    draft.exclude_genres,
    draft.exclude_languages,
    draft.avoid_tracks,
    draft.avoid_artists,
    draft.cluster,
    presets,
  ]);
  return { draft, presets, sig };
}

function equalWaveSettings(a: WaveSettingsSlice, b: WaveSettingsSlice): boolean {
  return a.sig === b.sig;
}

export function useWaveSettingsSlice(): WaveSettingsSlice {
  return useSlice('settings.core', selectWaveSettings, equalWaveSettings);
}
