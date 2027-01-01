import { memo } from 'react';
import { useT } from '../../i18n';
import { formatCount, imageProxyUrl, MinusIcon, PlayIcon, PlusIcon, SafeImg } from '../../ui';
import type { CosmosHover } from './cosmosPhysics';
import type { CosmosStar } from './types';

type CosmosStarTooltipProps = {
  hover: CosmosHover;
  canvasWidth: number;
  canvasHeight: number;
  canSeed: boolean;
  canAvoid: boolean;
  onEnter: () => void;
  onLeave: () => void;
  onPlay: (star: CosmosStar) => void;
  onSeed: (star: CosmosStar) => void;
  onAvoid: (star: CosmosStar) => void;
};

export const CosmosStarTooltip = memo(function CosmosStarTooltip({
  hover,
  canvasWidth,
  canvasHeight,
  canSeed,
  canAvoid,
  onEnter,
  onLeave,
  onPlay,
  onSeed,
  onAvoid,
}: CosmosStarTooltipProps) {
  const t = useT();
  const left = Math.max(10, Math.min(canvasWidth - 232, hover.x + 12));
  const top = Math.max(10, Math.min(canvasHeight - 102, hover.y - 42));
  const cover = imageProxyUrl(hover.star.artwork_url, 't200x200');

  return (
    <div
      className="wc-cosmos__tip"
      style={{ left, top }}
      role="dialog"
      aria-label={hover.star.title}
      onPointerEnter={onEnter}
      onPointerLeave={onLeave}
    >
      <div className="wc-cosmos__tip-top">
        <span className="wc-cosmos__tip-art">
          <SafeImg src={cover} alt="" className="wc-cosmos__tip-img" />
        </span>
        <div className="wc-cosmos__tip-body">
          <div className="wc-cosmos__tip-title">{hover.star.title}</div>
          <div className="wc-cosmos__tip-sub">{hover.star.artist}</div>
          <div className="wc-cosmos__tip-meta">
            <span
              className={hover.star.familiar ? 'wc-badge wc-badge--fam' : 'wc-badge wc-badge--new'}
            >
              {hover.star.familiar ? t('waveStarFamiliar') : t('waveStarNew')}
            </span>
            {hover.star.play_count > 0 && (
              <span className="wc-cosmos__tip-plays">{formatCount(hover.star.play_count)}</span>
            )}
          </div>
        </div>
      </div>

      <div className="wc-cosmos__tip-actions">
        <button
          type="button"
          className="wc-cosmos__tip-btn wc-cosmos__tip-btn--play"
          title={t('waveStarPlay')}
          aria-label={t('waveStarPlay')}
          onClick={() => onPlay(hover.star)}
        >
          <PlayIcon size={11} />
        </button>
        <button
          type="button"
          className="wc-cosmos__tip-btn"
          title={t('waveStarMoreLike')}
          aria-label={t('waveStarMoreLike')}
          disabled={!canSeed}
          onClick={() => onSeed(hover.star)}
        >
          <PlusIcon size={12} />
        </button>
        <button
          type="button"
          className="wc-cosmos__tip-btn wc-cosmos__tip-btn--avoid"
          title={t('waveStarAvoid')}
          aria-label={t('waveStarAvoid')}
          disabled={!canAvoid}
          onClick={() => onAvoid(hover.star)}
        >
          <MinusIcon size={12} />
        </button>
      </div>
    </div>
  );
});
