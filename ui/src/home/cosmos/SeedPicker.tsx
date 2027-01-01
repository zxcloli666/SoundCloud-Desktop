import { memo, useMemo } from 'react';
import { useT } from '../../i18n';
import { Segmented, type SegmentedOption } from '../../ui';
import { SeedSearchBox } from './SeedSearchBox';
import { MAX_WAVE_SEEDS, type WaveAnchor, type WaveSeedItem } from './types';

type SeedPickerProps = {
  anchor: WaveAnchor;
  seedTracks: ReadonlyArray<WaveSeedItem>;
  seedArtists: ReadonlyArray<WaveSeedItem>;
  onAnchorChange: (anchor: WaveAnchor) => void;
  onSeedsChange: (tracks: WaveSeedItem[], artists: WaveSeedItem[]) => void;
};

export const SeedPicker = memo(function SeedPicker({
  anchor,
  seedTracks,
  seedArtists,
  onAnchorChange,
  onSeedsChange,
}: SeedPickerProps) {
  const t = useT();

  const anchorOptions = useMemo<ReadonlyArray<SegmentedOption<WaveAnchor>>>(
    () => [
      { value: 'library', label: t('waveAnchorLibrary') },
      { value: 'recent', label: t('waveAnchorRecent') },
      { value: 'custom', label: t('waveAnchorCustom') },
    ],
    [t],
  );

  const totalSeeds = seedTracks.length + seedArtists.length;

  return (
    <div className="wc-group">
      <div className="wc-group__head">
        <span className="wc-label">{t('waveAnchorLabel')}</span>
        {anchor === 'custom' && (
          <span className="wc-meta">
            {totalSeeds}/{MAX_WAVE_SEEDS}
          </span>
        )}
      </div>
      <Segmented
        options={anchorOptions}
        value={anchor}
        onChange={onAnchorChange}
        ariaLabel={t('waveAnchorLabel')}
        className="wc-seg"
      />
      {anchor === 'custom' && (
        <SeedSearchBox
          tracks={seedTracks}
          artists={seedArtists}
          placeholder={t('waveSeedsPlaceholder')}
          onChange={onSeedsChange}
        />
      )}
    </div>
  );
});
