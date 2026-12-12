import { memo } from 'react';
import type { TrackRating as RatingData } from '../core/gen/rpc';
import { FilmIcon } from './HomeIcons';
import './TrackRating.css';

export type TrackRatingProps = {
  rating?: RatingData | null;
  quality?: string | null;
  hasVideo?: boolean;
  onArt?: boolean;
  dataUi?: 'track-rating' | 'player-rating';
};

function tierCode(tier: RatingData['tier']): string | null {
  switch (tier) {
    case 'analyzed':
      return 'A';
    case 'cached':
      return 'C';
    case 'failed':
      return 'F';
    default:
      return null;
  }
}

export const TrackRating = memo(function TrackRating({
  rating,
  quality,
  hasVideo = false,
  onArt = false,
  dataUi = 'track-rating',
}: TrackRatingProps) {
  const code = rating ? tierCode(rating.tier) : null;
  const resolvedQuality = rating?.quality ?? quality ?? null;
  if (!code && !hasVideo && !resolvedQuality) return null;

  return (
    <span
      data-ui={dataUi}
      data-tier={rating?.tier}
      data-hq={resolvedQuality ?? undefined}
      data-video={hasVideo ? 'true' : undefined}
      data-scheme={onArt ? 'dark' : undefined}
      className={onArt ? 'ui-rating is-art' : 'ui-rating'}
    >
      {hasVideo && (
        <span className="ui-rating__vid" aria-hidden="true">
          <FilmIcon size={10} />
        </span>
      )}
      {resolvedQuality && <span className="ui-rating__q">{resolvedQuality.toUpperCase()}</span>}
      {code && <span className="ui-rating__tier">{code}</span>}
    </span>
  );
});
