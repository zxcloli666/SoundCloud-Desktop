import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerReactionsView } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import {
  DislikeIcon,
  HeartIcon,
  HoldHeart,
  heartLabel,
  heartTitle,
  IconButton,
  PlaylistAddIcon,
  useHeartGesture,
} from '../ui';

function readCurrentUrn(): string | null {
  const view = store.get('ui.player_reactions') as PlayerReactionsView | undefined;
  return view?.urn ?? null;
}

export const LikeBtn = memo(function LikeBtn() {
  const t = useT();
  const usable = useSlice('ui.player_reactions', (r) => r?.usable ?? false);
  const liked = useSlice('ui.player_reactions', (r) => r?.liked ?? false);
  const superliked = useSlice('ui.player_reactions', (r) => r?.superliked ?? false);

  const onTap = useCallback(() => {
    const urn = readCurrentUrn();
    if (urn) void rpc('ui.like_track', { urn, on: !liked }).catch(() => {});
  }, [liked]);

  const onSuperlike = useCallback(() => {
    const urn = readCurrentUrn();
    if (!urn) return false;
    return rpc('ui.superlike_track', { urn, on: !superliked }).catch(() => false);
  }, [superliked]);

  const gesture = useHeartGesture({
    superliked,
    disabled: !usable,
    onTap,
    onSuperlike,
  });

  if (!usable) {
    return (
      <IconButton
        variant="ghost"
        size="md"
        round
        disabled
        aria-label={t('like')}
        data-ui="player-like"
        className="npb-btn"
        icon={<HeartIcon size={16} />}
      />
    );
  }

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      active={liked || superliked}
      aria-pressed={liked || superliked}
      aria-label={heartLabel(t, liked, superliked)}
      title={heartTitle(t, liked, superliked)}
      data-ui="player-like"
      data-holding={gesture.holding ? 'true' : undefined}
      className="npb-btn"
      icon={<HoldHeart liked={liked} superliked={superliked} size={16} gesture={gesture} />}
      {...gesture.handlers}
    />
  );
});

export const DislikeBtn = memo(function DislikeBtn() {
  const t = useT();
  const usable = useSlice('ui.player_reactions', (r) => r?.usable ?? false);
  const disliked = useSlice('ui.player_reactions', (r) => r?.disliked ?? false);

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      disabled={!usable}
      danger={disliked}
      aria-pressed={disliked}
      aria-label={disliked ? t('removeDislike') : t('dislike')}
      title={disliked ? t('removeDislike') : t('dislike')}
      data-ui="player-dislike"
      className="npb-btn"
      icon={<DislikeIcon size={16} />}
      onClick={() => {
        const urn = readCurrentUrn();
        if (!urn) return;
        if (disliked) {
          void rpc('library.set_disliked', { urn, on: false }).catch(() => {});
        } else {
          void rpc('library.dislike', { urn }).catch(() => {});
        }
      }}
    />
  );
});

export const AddToPlaylistBtn = memo(function AddToPlaylistBtn() {
  const t = useT();
  const usable = useSlice('ui.player_reactions', (r) => r?.usable ?? false);

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      disabled={!usable}
      aria-label={t('addToPlaylist')}
      title={t('addToPlaylist')}
      data-ui="player-playlist"
      className="npb-btn"
      icon={<PlaylistAddIcon size={16} />}
      onClick={() => {
        const urn = readCurrentUrn();
        if (urn) void rpc('ui.open_playlist_picker', { urn }).catch(() => {});
      }}
    />
  );
});
