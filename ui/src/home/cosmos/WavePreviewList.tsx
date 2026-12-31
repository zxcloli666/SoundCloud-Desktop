import { memo } from 'react';
import { useT } from '../../i18n';
import { formatCount, imageProxyUrl, PlayIcon, SafeImg, Skeleton } from '../../ui';
import type { CosmosStar } from './types';

const PREVIEW_SKELETONS = [0, 1, 2, 3, 4];

type WavePreviewListProps = {
  picked: ReadonlyArray<CosmosStar>;
  loading: boolean;
  failed: boolean;
  onPlayTrack: (star: CosmosStar) => void;
};

export const WavePreviewList = memo(function WavePreviewList({
  picked,
  loading,
  failed,
  onPlayTrack,
}: WavePreviewListProps) {
  const t = useT();

  return (
    <div className="wc-preview">
      <div className="wc-preview__head">
        <span className="wc-label">{t('wavePreviewTitle')}</span>
        {picked.length > 0 && <span className="wc-meta">{picked.length}</span>}
      </div>

      {loading && picked.length === 0 ? (
        <div className="wc-preview__list" aria-busy="true">
          {PREVIEW_SKELETONS.map((idx) => (
            <div key={idx} className="wc-preview__skel">
              <Skeleton width={34} height={34} radius={8} />
              <div className="wc-preview__skel-lines">
                <Skeleton width="64%" height={11} radius={5} />
                <Skeleton width="42%" height={10} radius={5} />
              </div>
            </div>
          ))}
        </div>
      ) : picked.length > 0 ? (
        <ul className="wc-preview__list">
          {picked.map((track) => {
            const art = imageProxyUrl(track.artwork_url, 't200x200');
            return (
              <li key={track.id}>
                <button type="button" className="wc-track" onClick={() => onPlayTrack(track)}>
                  <span className="wc-track__art">
                    <SafeImg src={art} alt="" className="wc-track__img" />
                    <span className="wc-track__play" aria-hidden="true">
                      <PlayIcon size={12} />
                    </span>
                  </span>
                  <span className="wc-track__info">
                    <span className="wc-track__title">{track.title}</span>
                    <span className="wc-track__artist">{track.artist}</span>
                  </span>
                  <span className="wc-track__right">
                    {track.play_count > 0 && (
                      <span className="wc-track__plays">{formatCount(track.play_count)}</span>
                    )}
                    <span
                      className={
                        track.familiar ? 'wc-badge wc-badge--fam' : 'wc-badge wc-badge--new'
                      }
                    >
                      {track.familiar ? t('waveStarFamiliar') : t('waveStarNew')}
                    </span>
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      ) : (
        <p className="wc-preview__empty">
          {failed ? t('wavePreviewError') : t('wavePreviewEmpty')}
        </p>
      )}
    </div>
  );
});
