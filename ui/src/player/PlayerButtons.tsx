import { type MouseEvent, memo, type ReactNode } from 'react';
import { useMobileUi, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { SoundBtn } from '../sound';
import { TogetherButton } from '../together';
import { DiscIcon, EllipsisIcon, IconButton, TrackRating } from '../ui';
import { VoiceMicButton } from '../voice';
import { PlayerBlockBtn } from './PlayerBlockBtn';
import { AddToPlaylistBtn, DislikeBtn, LikeBtn } from './PlayerReactions';
import { LyricsBtn, PlayerVolume, QueueBtn } from './PlayerTools';
import { RepeatBtn, ShuffleBtn } from './PlayerTransport';

const AlbumBtn = memo(function AlbumBtn() {
  const t = useT();
  const albumRoute = useSlice('ui.player_track', (v) => v?.album_route ?? null);
  const albumTitle = useSlice('ui.player_track', (v) => v?.album_title ?? null);

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      disabled={!albumRoute}
      aria-label={albumTitle ?? t('apPlayerAlbum')}
      title={albumTitle ?? t('apPlayerAlbum')}
      data-ui="player-album"
      className="npb-btn"
      icon={<DiscIcon size={16} />}
      onClick={() => {
        if (albumRoute) navigate(albumRoute);
      }}
    />
  );
});

type QualitySnap = Pick<PlayerTrackView, 'urn' | 'is_local' | 'quality' | 'rating' | 'has_video'>;

function sameQuality(a: QualitySnap | null, b: QualitySnap | null): boolean {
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

const QualityBadgeBtn = memo(function QualityBadgeBtn() {
  const t = useT();
  const info = useSlice(
    'ui.player_track',
    (v): QualitySnap | null =>
      v?.urn
        ? {
            urn: v.urn,
            is_local: v.is_local,
            quality: v.quality,
            rating: v.rating,
            has_video: v.has_video,
          }
        : null,
    sameQuality,
  );
  if (!info) return null;
  if (info.is_local) {
    return (
      <div data-ui="player-quality" className="npb-qual-wrap">
        <span className="npb-qual">{t('localTrack')}</span>
      </div>
    );
  }
  const hasTier =
    info.rating?.tier === 'analyzed' ||
    info.rating?.tier === 'cached' ||
    info.rating?.tier === 'failed';
  if (!info.quality && !info.rating?.quality && !hasTier && !info.has_video) return null;
  return (
    <div data-ui="player-quality" className="npb-qual-wrap">
      <TrackRating
        rating={info.rating}
        quality={info.quality}
        hasVideo={info.has_video}
        dataUi="player-rating"
      />
    </div>
  );
});

const MoreBtn = memo(function MoreBtn() {
  const t = useT();
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      disabled={!urn}
      aria-label={t('apPlayerMore')}
      title={t('apPlayerMore')}
      data-ui="player-more"
      className="npb-btn"
      icon={<EllipsisIcon size={16} />}
      onClick={(e: MouseEvent) => {
        if (urn) openTrackMenu(e, { urn, surface: 'player', above: true });
      }}
    />
  );
});

const TogetherSlot = memo(function TogetherSlot() {
  return (
    <ProfileScope id="together-button">
      <TogetherButton />
    </ProfileScope>
  );
});

const MicSlot = memo(function MicSlot() {
  const mobile = useMobileUi();
  if (mobile) return null;
  return (
    <ProfileScope id="voice-mic">
      <VoiceMicButton />
    </ProfileScope>
  );
});

export function renderPlayerButton(id: string): ReactNode {
  switch (id) {
    case 'like':
      return <LikeBtn />;
    case 'dislike':
      return <DislikeBtn />;
    case 'addToPlaylist':
      return <AddToPlaylistBtn />;
    case 'album':
      return <AlbumBtn />;
    case 'block':
      return <PlayerBlockBtn />;
    case 'quality':
      return <QualityBadgeBtn />;
    case 'more':
      return <MoreBtn />;
    case 'shuffle':
      return <ShuffleBtn />;
    case 'repeat':
      return <RepeatBtn />;
    case 'together':
      return <TogetherSlot />;
    case 'mic':
      return <MicSlot />;
    case 'sound':
      return <SoundBtn />;
    case 'lyrics':
      return <LyricsBtn />;
    case 'queue':
      return <QueueBtn />;
    case 'volume':
      return <PlayerVolume />;
    default:
      return null;
  }
}
