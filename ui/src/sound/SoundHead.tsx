import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { BookmarkMarkIcon, Chip, IconButton, RotateCcwIcon, TrackRating } from '../ui';

type Badge = Pick<PlayerTrackView, 'urn' | 'isLocal' | 'quality' | 'rating' | 'hasVideo'>;

function sameBadge(a: Badge | null, b: Badge | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn &&
    a.isLocal === b.isLocal &&
    a.quality === b.quality &&
    a.hasVideo === b.hasVideo &&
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
            isLocal: v.isLocal,
            quality: v.quality,
            rating: v.rating,
            hasVideo: v.hasVideo,
          }
        : null,
    sameBadge,
  );
  if (!badge) return null;
  if (badge.isLocal) {
    return <span className="sound-q">{t('localTrack')}</span>;
  }
  return (
    <>
      {badge.quality && (
        <span className={badge.quality === 'sq' ? 'sound-q' : 'sound-q is-hi'}>
          {badge.quality.toUpperCase()}
        </span>
      )}
      <TrackRating rating={badge.rating} hasVideo={badge.hasVideo} dataUi="player-rating" />
    </>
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
