import { memo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerReactionsView, RepeatMode } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  DislikeIcon,
  HeartIcon,
  NextIcon,
  OpenExternalIcon,
  PauseIcon,
  PlayIcon,
  PlaylistAddIcon,
  PrevIcon,
  RepeatIcon,
  ShuffleIcon,
} from '../ui';
import './LyricsControls.css';

const HOLD_MS = 520;

type QueueFlags = {
  shuffle: boolean;
  repeat: RepeatMode;
};

function sameQueueFlags(a: QueueFlags, b: QueueFlags): boolean {
  return a.shuffle === b.shuffle && a.repeat === b.repeat;
}

type ReactionFlags = {
  usable: boolean;
  liked: boolean;
  superliked: boolean;
  disliked: boolean;
};

function sameReactions(a: ReactionFlags, b: ReactionFlags): boolean {
  return (
    a.usable === b.usable &&
    a.liked === b.liked &&
    a.superliked === b.superliked &&
    a.disliked === b.disliked
  );
}

const LikeButton = memo(function LikeButton({
  urn,
  liked,
  superliked,
}: {
  urn: string;
  liked: boolean;
  superliked: boolean;
}) {
  const t = useT();
  const holdTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const heldRef = useRef(false);

  const clearHold = () => {
    if (holdTimer.current !== null) {
      clearTimeout(holdTimer.current);
      holdTimer.current = null;
    }
  };

  return (
    <button
      type="button"
      aria-pressed={liked || superliked}
      aria-label={liked ? t('unlike') : t('like')}
      title={superliked ? t('superlike') : liked ? t('unlike') : t('like')}
      className={liked || superliked ? 'ly-ctrl__btn is-accent' : 'ly-ctrl__btn'}
      onPointerDown={() => {
        heldRef.current = false;
        clearHold();
        holdTimer.current = setTimeout(() => {
          heldRef.current = true;
          holdTimer.current = null;
          void rpc('library.superlike', { urn, on: !superliked }).catch(() => {});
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
        void rpc('library.like', { urn, on: !liked }).catch(() => {});
      }}
    >
      <HeartIcon size={19} filled={liked || superliked} />
    </button>
  );
});

export const LyricsControls = memo(function LyricsControls({
  urn,
  isLocal,
}: {
  urn: string;
  isLocal: boolean;
}) {
  const t = useT();
  const playing = useSlice('player.now', (now) => now?.playing ?? false);
  const queueFlags = useSlice(
    'player.queue',
    (q): QueueFlags => ({
      shuffle: q?.shuffle ?? false,
      repeat: q?.repeat ?? 'off',
    }),
    sameQueueFlags,
  );
  const react = useSlice(
    'ui.player_reactions',
    (r: PlayerReactionsView | undefined): ReactionFlags => ({
      usable: r?.usable ?? false,
      liked: r?.liked ?? false,
      superliked: r?.superliked ?? false,
      disliked: r?.disliked ?? false,
    }),
    sameReactions,
  );

  const remote = !isLocal && react.usable;

  return (
    <div className="ly-ctrl">
      {remote && (
        <>
          <button
            type="button"
            className="ly-ctrl__btn is-sm"
            aria-label={t('addToPlaylist')}
            title={t('addToPlaylist')}
            onClick={() => void rpc('ui.open_playlist_picker', { urn }).catch(() => {})}
          >
            <PlaylistAddIcon size={18} />
          </button>
          <LikeButton urn={urn} liked={react.liked} superliked={react.superliked} />
        </>
      )}

      <button
        type="button"
        className={queueFlags.shuffle ? 'ly-ctrl__btn is-sm is-accent' : 'ly-ctrl__btn is-sm'}
        aria-pressed={queueFlags.shuffle}
        aria-label={t('shuffle')}
        title={t('shuffle')}
        onClick={() => void rpc('player.toggle_shuffle').catch(() => {})}
      >
        <ShuffleIcon size={16} />
      </button>

      <button
        type="button"
        className="ly-ctrl__btn is-skip"
        aria-label={t('prev')}
        title={t('prev')}
        onClick={() => void rpc('player.prev').catch(() => {})}
      >
        <PrevIcon size={19} />
      </button>

      <button
        type="button"
        className="ly-ctrl__play"
        aria-label={playing ? t('pause') : t('play')}
        title={playing ? t('pause') : t('play')}
        onClick={() => void rpc('player.toggle').catch(() => {})}
      >
        {playing ? <PauseIcon size={20} /> : <PlayIcon size={20} />}
      </button>

      <button
        type="button"
        className="ly-ctrl__btn is-skip"
        aria-label={t('next')}
        title={t('next')}
        onClick={() => void rpc('player.next').catch(() => {})}
      >
        <NextIcon size={19} />
      </button>

      <button
        type="button"
        className={
          queueFlags.repeat !== 'off' ? 'ly-ctrl__btn is-sm is-accent' : 'ly-ctrl__btn is-sm'
        }
        aria-pressed={queueFlags.repeat !== 'off'}
        aria-label={queueFlags.repeat === 'one' ? t('repeatOne') : t('repeat')}
        title={queueFlags.repeat === 'one' ? t('repeatOne') : t('repeat')}
        onClick={() => void rpc('player.toggle_repeat').catch(() => {})}
      >
        <RepeatIcon size={16} one={queueFlags.repeat === 'one'} />
      </button>

      {remote && (
        <>
          <button
            type="button"
            className={react.disliked ? 'ly-ctrl__btn is-danger' : 'ly-ctrl__btn'}
            aria-pressed={react.disliked}
            aria-label={react.disliked ? t('removeDislike') : t('dislike')}
            title={react.disliked ? t('removeDislike') : t('dislike')}
            onClick={() => {
              if (react.disliked) {
                void rpc('library.set_disliked', { urn, on: false }).catch(() => {});
              } else {
                void rpc('library.dislike', { urn }).catch(() => {});
              }
            }}
          >
            <DislikeIcon size={17} />
          </button>
          <button
            type="button"
            className="ly-ctrl__btn is-sm"
            aria-label={t('lyOpenTrackPage')}
            title={t('lyOpenTrackPage')}
            onClick={() => {
              void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
              navigate(`/track/${encodeURIComponent(urn)}`);
            }}
          >
            <OpenExternalIcon size={16} />
          </button>
        </>
      )}
    </div>
  );
});
