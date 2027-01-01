import { memo } from 'react';
import { useT } from '../../i18n';
import { SeedSearchBox } from './SeedSearchBox';
import { MAX_WAVE_SEEDS, type WaveSeedItem } from './types';

type AvoidPickerProps = {
  avoidTracks: ReadonlyArray<WaveSeedItem>;
  avoidArtists: ReadonlyArray<WaveSeedItem>;
  onChange: (tracks: WaveSeedItem[], artists: WaveSeedItem[]) => void;
};

export const AvoidPicker = memo(function AvoidPicker({
  avoidTracks,
  avoidArtists,
  onChange,
}: AvoidPickerProps) {
  const t = useT();
  const total = avoidTracks.length + avoidArtists.length;

  return (
    <div className="wc-group">
      <div className="wc-group__head">
        <span className="wc-label">{t('waveAvoidLabel')}</span>
        <span className="wc-meta">
          {total}/{MAX_WAVE_SEEDS}
        </span>
      </div>
      <SeedSearchBox
        tracks={avoidTracks}
        artists={avoidArtists}
        placeholder={t('waveAvoidPlaceholder')}
        mode="avoid"
        onChange={onChange}
      />
    </div>
  );
});
