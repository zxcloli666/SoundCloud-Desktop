import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { BookmarkMarkIcon, Chip, IconButton, RotateCcwIcon, TrackRating } from '../ui';

type Badge = Pick<PlayerTrackView, 'urn' | 'is_local' | 'quality' | 'rating' | 'has_video'>;

function sameBadge(a: Badge | null, b: Badge | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn &&
    a.is_local === b.is_local &&
    a.quality === b.quality &&
    a.has_video === b.has_video &&
    a.rating?.tier === b.rating?.tier &&
    a.rating?.quality === b.rating?.quality
  );
}

const TrackBadges = memo(function TrackBadges() {
  const t = useT();
  const badge = useSlice(
    'ui.player_track',
    (v): Badge | null =>
      v?.urn
        ? {
            urn: v.urn,
            is_local: v.is_local,
            quality: v.quality,
            rating: v.rating,
            has_video: v.has_video,
          }
        : null,
    sameBadge,
  );
  if (!badge) return null;
  if (badge.is_local) {
    return <span className="sound-q">{t('localTrack')}</span>;
  }
  return (
    <TrackRating
      rating={badge.rating}
      quality={badge.quality}
      hasVideo={badge.has_video}
      dataUi="player-rating"
    />
  );
});

const Remember = memo(function Remember() {
  const t = useT();
  const hasTrack = useSlice('player.now', (s) => Boolean(s?.track));
  const saved = useSlice('sound.track', (s) => s?.saved ?? false);
  if (!hasTrack) return null;
  return (
    <Chip
      dataUi="sound-remember"
      active={saved}
      aria-pressed={saved}
      title={saved ? t('sndRememberHintOn') : t('sndRememberHintOff')}
      className="snd-chip"
      icon={<BookmarkMarkIcon size={12} filled={saved} />}
      label={t('sndRemember')}
      onClick={() => void rpc(saved ? 'sound.forget' : 'sound.remember').catch(() => {})}
    />
  );
});

export const SoundHead = memo(function SoundHead() {
  const t = useT();
  const changed = useSlice('sound.tokens', (s) => s?.changed ?? false);

  return (
    <div className="sound-head">
      <h3 className="sound-head__title">{t('sndButton')}</h3>
      <div className="sound-head__badges">
        <TrackBadges />
      </div>
      <div className="sound-head__acts">
        {changed && (
          <IconButton
            variant="ghost"
            size="sm"
            round
            data-ui="sound-reset"
            title={t('sndReset')}
            aria-label={t('sndReset')}
            icon={<RotateCcwIcon size={14} />}
            onClick={() => void rpc('sound.reset').catch(() => {})}
          />
        )}
        <Remember />
      </div>
    </div>
  );
});
