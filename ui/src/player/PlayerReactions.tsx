import { memo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerReactionsView } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { DislikeIcon, HeartIcon, IconButton, PlaylistAddIcon } from '../ui';

const HOLD_MS = 520;

type ReactionFlags = {
  usable: boolean;
  liked: boolean;
  superliked: boolean;
  disliked: boolean;
};

function sameFlags(a: ReactionFlags, b: ReactionFlags): boolean {
  return (
    a.usable === b.usable &&
    a.liked === b.liked &&
    a.superliked === b.superliked &&
    a.disliked === b.disliked
  );
}

function readCurrentUrn(): string | null {
  const view = store.get('ui.player_reactions') as PlayerReactionsView | undefined;
  return view?.urn ?? null;
}

export const PlayerReactions = memo(function PlayerReactions() {
  const t = useT();
  const flags = useSlice(
    'ui.player_reactions',
    (r): ReactionFlags => ({
      usable: r?.usable ?? false,
      liked: r?.liked ?? false,
      superliked: r?.superliked ?? false,
      disliked: r?.disliked ?? false,
    }),
    sameFlags,
  );
  const holdTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const heldRef = useRef(false);

  const clearHold = () => {
    if (holdTimer.current !== null) {
      clearTimeout(holdTimer.current);
      holdTimer.current = null;
    }
  };

  const onLikeDown = () => {
    heldRef.current = false;
    clearHold();
    holdTimer.current = setTimeout(() => {
      heldRef.current = true;
      holdTimer.current = null;
      const urn = readCurrentUrn();
      if (urn) void rpc('library.superlike', { urn, on: !flags.superliked }).catch(() => {});
    }, HOLD_MS);
  };

  const onLikeClick = () => {
    if (heldRef.current) {
      heldRef.current = false;
      return;
    }
    const urn = readCurrentUrn();
    if (urn) void rpc('library.like', { urn, on: !flags.liked }).catch(() => {});
  };

  const onDislike = () => {
    const urn = readCurrentUrn();
    if (!urn) return;
    if (flags.disliked) {
      void rpc('library.set_disliked', { urn, on: false }).catch(() => {});
    } else {
      void rpc('library.dislike', { urn }).catch(() => {});
    }
  };

  const onPlaylist = () => {
    const urn = readCurrentUrn();
    if (urn) void rpc('ui.open_playlist_picker', { urn }).catch(() => {});
  };

  if (!flags.usable) {
    return (
      <div data-ui="player-zone" data-zone="left" className="npb-track-btns">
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
        <IconButton
          variant="ghost"
          size="md"
          round
          disabled
          aria-label={t('dislike')}
          data-ui="player-dislike"
          className="npb-btn"
          icon={<DislikeIcon size={16} />}
        />
        <IconButton
          variant="ghost"
          size="md"
          round
          disabled
          aria-label={t('addToPlaylist')}
          data-ui="player-playlist"
          className="npb-btn"
          icon={<PlaylistAddIcon size={16} />}
        />
      </div>
    );
  }

  return (
    <div data-ui="player-zone" data-zone="left" className="npb-track-btns">
      <IconButton
        variant="ghost"
        size="md"
        round
        active={flags.liked || flags.superliked}
        aria-pressed={flags.liked || flags.superliked}
        aria-label={flags.liked ? t('unlike') : t('like')}
        title={flags.superliked ? t('superlike') : flags.liked ? t('unlike') : t('like')}
        data-ui="player-like"
        className="npb-btn"
        icon={<HeartIcon size={16} filled={flags.liked || flags.superliked} />}
        onPointerDown={onLikeDown}
        onPointerUp={clearHold}
        onPointerLeave={clearHold}
        onPointerCancel={clearHold}
        onClick={onLikeClick}
      />
      <IconButton
        variant="ghost"
        size="md"
        round
        danger={flags.disliked}
        aria-pressed={flags.disliked}
        aria-label={flags.disliked ? t('removeDislike') : t('dislike')}
        title={flags.disliked ? t('removeDislike') : t('dislike')}
        data-ui="player-dislike"
        className="npb-btn"
        icon={<DislikeIcon size={16} />}
        onClick={onDislike}
      />
      <IconButton
        variant="ghost"
        size="md"
        round
        aria-label={t('addToPlaylist')}
        title={t('addToPlaylist')}
        data-ui="player-playlist"
        className="npb-btn"
        icon={<PlaylistAddIcon size={16} />}
        onClick={onPlaylist}
      />
    </div>
  );
});
