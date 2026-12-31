import { memo, useMemo } from 'react';
import { useT } from '../../i18n';
import {
  Chip,
  ClockIcon,
  HeartIcon,
  Segmented,
  type SegmentedOption,
  WaveGenreFilter,
  WaveLanguageFilter,
} from '../../ui';
import { AvoidPicker } from './AvoidPicker';
import type { WaveDuration, WaveEra, WaveTuningDraft, WaveVersions } from './types';

type WaveTabFiltersProps = {
  draft: WaveTuningDraft;
  onChange: (updater: (prev: WaveTuningDraft) => WaveTuningDraft) => void;
};

export const WaveTabFilters = memo(function WaveTabFilters({
  draft,
  onChange,
}: WaveTabFiltersProps) {
  const t = useT();

  const versionOptions = useMemo<ReadonlyArray<SegmentedOption<WaveVersions>>>(
    () => [
      { value: 'all', label: t('waveVersionsAll') },
      { value: 'no_remixes', label: t('waveVersionsNoRemixes') },
      { value: 'originals', label: t('waveVersionsOriginals') },
    ],
    [t],
  );

  const eraOptions = useMemo<ReadonlyArray<SegmentedOption<WaveEra>>>(
    () => [
      { value: 'all', label: t('waveEraAll') },
      { value: 'new', label: t('waveEraNew') },
      { value: 'fresh', label: t('waveEraFresh') },
      { value: 'classic', label: t('waveEraClassic') },
    ],
    [t],
  );

  const durationOptions = useMemo<ReadonlyArray<SegmentedOption<WaveDuration>>>(
    () => [
      { value: 'all', label: t('waveDurationAll') },
      { value: 'short', label: t('waveDurationShort') },
      { value: 'medium', label: t('waveDurationMedium') },
      { value: 'long', label: t('waveDurationLong') },
    ],
    [t],
  );

  return (
    <div className="wc-tab-pane">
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

      <div className="wc-group">
        <span className="wc-label">{t('waveEraLabel')}</span>
        <Segmented
          options={eraOptions}
          value={draft.era}
          onChange={(era) => onChange((prev) => ({ ...prev, era, active_preset: null }))}
          ariaLabel={t('waveEraLabel')}
          className="wc-seg"
        />
      </div>

      <div className="wc-group">
        <span className="wc-label">{t('waveDurationLabel')}</span>
        <Segmented
          options={durationOptions}
          value={draft.duration}
          onChange={(duration) => onChange((prev) => ({ ...prev, duration, active_preset: null }))}
          ariaLabel={t('waveDurationLabel')}
          className="wc-seg"
        />
      </div>

      <div className="wc-group">
        <span className="wc-label">{t('waveSectionInclude')}</span>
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

      <div className="wc-group">
        <span className="wc-label">{t('waveSectionExclude')}</span>
        <div className="wc-chips-row">
          <WaveLanguageFilter
            mode="exclude"
            value={draft.exclude_languages}
            onChange={(exclude_languages) =>
              onChange((prev) => ({ ...prev, exclude_languages, active_preset: null }))
            }
          />
          <WaveGenreFilter
            mode="exclude"
            value={draft.exclude_genres}
            onChange={(exclude_genres) =>
              onChange((prev) => ({ ...prev, exclude_genres, active_preset: null }))
            }
          />
        </div>
      </div>

      <AvoidPicker
        avoidTracks={draft.avoid_tracks}
        avoidArtists={draft.avoid_artists}
        onChange={(avoid_tracks, avoid_artists) =>
          onChange((prev) => ({ ...prev, avoid_tracks, avoid_artists, active_preset: null }))
        }
      />
    </div>
  );
});
