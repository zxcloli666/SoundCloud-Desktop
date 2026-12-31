import { memo, useMemo } from 'react';
import { useT } from '../../i18n';
import {
  Chip,
  ClockIcon,
  HeartIcon,
  Segmented,
  type SegmentedOption,
  Slider,
  WaveGenreFilter,
  WaveLanguageFilter,
} from '../../ui';
import { SeedPicker } from './SeedPicker';
import type { WavePreset, WaveTuningDraft, WaveVersions } from './types';
import { WavePresetBar } from './WavePresetBar';

type ControlsProps = {
  draft: WaveTuningDraft;
  customPresets: ReadonlyArray<WavePreset>;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
  onSavePreset: (name: string) => void;
  onDeletePreset: (id: string) => void;
};

export const WaveConstructorControls = memo(function WaveConstructorControls({
  draft,
  customPresets,
  onChange,
  onSavePreset,
  onDeletePreset,
}: ControlsProps) {
  const t = useT();

  const versionOptions = useMemo<ReadonlyArray<SegmentedOption<WaveVersions>>>(
    () => [
      { value: 'all', label: t('waveVersionsAll') },
      { value: 'no_remixes', label: t('waveVersionsNoRemixes') },
      { value: 'originals', label: t('waveVersionsOriginals') },
    ],
    [t],
  );

  const discoveryPct = Math.round(draft.discovery * 100);
  const popPct = Math.round(draft.popularity * 100);
  const popState =
    popPct <= 35 ? t('wavePopUnder') : popPct >= 65 ? t('wavePopHits') : t('wavePopBalance');

  return (
    <div className="wc-controls">
      <WavePresetBar
        draft={draft}
        customPresets={customPresets}
        onChange={onChange}
        onSavePreset={onSavePreset}
        onDeletePreset={onDeletePreset}
      />

      <SeedPicker
        anchor={draft.anchor}
        seedTracks={draft.seed_tracks}
        seedArtists={draft.seed_artists}
        onAnchorChange={(anchor) => onChange((prev) => ({ ...prev, anchor, active_preset: null }))}
        onSeedsChange={(seed_tracks, seed_artists) =>
          onChange((prev) => ({
            ...prev,
            seed_tracks,
            seed_artists,
            active_preset: null,
          }))
        }
      />

      <div className="wc-slider-block">
        <div className="wc-slider-head">
          <span className="wc-slider-end">{t('waveDiscoveryMine')}</span>
          <span className="wc-slider-val">{discoveryPct}%</span>
          <span className="wc-slider-end">{t('waveDiscoveryOpen')}</span>
        </div>
        <Slider
          value={discoveryPct}
          min={0}
          max={100}
          step={5}
          snapPoints={[50]}
          snapRadius={4}
          ariaLabel={`${t('waveDiscoveryMine')} / ${t('waveDiscoveryOpen')}`}
          formatTip={(v) => `${Math.round(v)}%`}
          onChange={(v) =>
            onChange((prev) => ({
              ...prev,
              discovery: v / 100,
              active_preset: null,
            }))
          }
          onDoubleClick={() =>
            onChange((prev) => ({ ...prev, discovery: 0.5, active_preset: null }))
          }
        />
      </div>

      <div className="wc-slider-block">
        <div className="wc-slider-head">
          <span className="wc-slider-end">{t('wavePopUnder')}</span>
          <span className="wc-slider-val">{popState}</span>
          <span className="wc-slider-end">{t('wavePopHits')}</span>
        </div>
        <Slider
          value={popPct}
          min={0}
          max={100}
          step={5}
          snapPoints={[50]}
          snapRadius={4}
          ariaLabel={`${t('wavePopUnder')} / ${t('wavePopHits')}`}
          formatTip={(v) =>
            v <= 35 ? t('wavePopUnder') : v >= 65 ? t('wavePopHits') : t('wavePopBalance')
          }
          onChange={(v) =>
            onChange((prev) => ({
              ...prev,
              popularity: v / 100,
              active_preset: null,
            }))
          }
          onDoubleClick={() =>
            onChange((prev) => ({ ...prev, popularity: 0.5, active_preset: null }))
          }
        />
      </div>

      <div className="wc-group">
        <span className="wc-label">{t('waveVersionsLabel')}</span>
        <Segmented
          options={versionOptions}
          value={draft.versions}
          onChange={(versions) => onChange((prev) => ({ ...prev, versions, active_preset: null }))}
          ariaLabel={t('waveVersionsLabel')}
          className="wc-seg"
        />
      </div>

      <div className="wc-chips-row">
        <WaveLanguageFilter
          value={draft.languages}
          onChange={(languages) =>
            onChange((prev) => ({ ...prev, languages, active_preset: null }))
          }
        />
        <WaveGenreFilter
          value={draft.genres}
          onChange={(genres) => onChange((prev) => ({ ...prev, genres, active_preset: null }))}
        />
        <Chip
          toggle
          active={draft.hide_listened}
          icon={<ClockIcon size={12} />}
          label={t('homeHideListened')}
          onClick={() =>
            onChange((prev) => ({
              ...prev,
              hide_listened: !prev.hide_listened,
              active_preset: null,
            }))
          }
        />
        <Chip
          toggle
          active={draft.hide_liked}
          icon={<HeartIcon size={12} filled={draft.hide_liked} />}
          label={t('waveNoLiked')}
          onClick={() =>
            onChange((prev) => ({
              ...prev,
              hide_liked: !prev.hide_liked,
              active_preset: null,
            }))
          }
        />
      </div>
    </div>
  );
});
