import { memo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerReactionsView } from '../core/gen/rpc';
import * as store from '../core/store';
import { useT } from '../i18n';
import { DislikeIcon, HeartIcon, IconButton, PlaylistAddIcon } from '../ui';

const HOLD_MS = 520;

function readCurrentUrn(): string | null {
  const view = store.get('ui.player_reactions') as PlayerReactionsView | undefined;
  return view?.urn ?? null;
}

export const LikeBtn = memo(function LikeBtn() {
  const t = useT();
  const usable = useSlice('ui.player_reactions', (r) => r?.usable ?? false);
  const liked = useSlice('ui.player_reactions', (r) => r?.liked ?? false);
  const superliked = useSlice('ui.player_reactions', (r) => r?.superliked ?? false);
  const holdTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const heldRef = useRef(false);

  const clearHold = () => {
    if (holdTimer.current !== null) {
      clearTimeout(holdTimer.current);
      holdTimer.current = null;
    }
  };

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
      aria-label={liked ? t('unlike') : t('like')}
      title={superliked ? t('superlike') : liked ? t('unlike') : t('like')}
      data-ui="player-like"
      className="npb-btn"
      icon={<HeartIcon size={16} filled={liked || superliked} />}
      onPointerDown={() => {
        heldRef.current = false;
        clearHold();
        holdTimer.current = setTimeout(() => {
          heldRef.current = true;
          holdTimer.current = null;
          const urn = readCurrentUrn();
          if (urn) void rpc('library.superlike', { urn, on: !superliked }).catch(() => {});
        }, HOLD_MS);
      }}
      onPointerUp={clearHold}
      onPointerLeave={clearHold}
      onPointerCancel={clearHold}
      onClick={() => {
        if (heldRef.current) {
          heldRef.current = false;
          return;
        }
        const urn = readCurrentUrn();
        if (urn) void rpc('library.like', { urn, on: !liked }).catch(() => {});
      }}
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
