import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { isPageVisible, rpc, subscribeVisibility, useConnectionStatus, useSlice } from '../core';
import { useT } from '../i18n';
import { DislikeIcon, HeartIcon, IconButton, PlaylistAddIcon } from '../ui';
import './DeckReactions.css';

const LOCAL_PREFIX = 'local:track:';
const HOLD_MS = 550;

type ReactionFlags = {
  liked: boolean;
  superliked: boolean;
  disliked: boolean;
};

function sameFlags(a: ReactionFlags, b: ReactionFlags): boolean {
  return a.liked === b.liked && a.superliked === b.superliked && a.disliked === b.disliked;
}

const DeckReactionsActive = memo(function DeckReactionsActive({
  urn,
  disabled,
}: {
  urn: string;
  disabled: boolean;
}) {
  const t = useT();
  const isLocal = urn.startsWith(LOCAL_PREFIX);
  const flags = useSlice(
    `reaction:${urn}`,
    (r): ReactionFlags => ({
      liked: r?.liked ?? false,
      superliked: r?.superliked ?? false,
      disliked: r?.disliked ?? false,
    }),
    sameFlags,
  );

  const [holdProgress, setHoldProgress] = useState(0);
  const rafRef = useRef(0);
  const startRef = useRef(0);
  const triggeredRef = useRef(false);

  const stopHold = useCallback(() => {
    if (rafRef.current) {
      cancelAnimationFrame(rafRef.current);
      rafRef.current = 0;
    }
    startRef.current = 0;
    setHoldProgress(0);
  }, []);

  useEffect(() => {
    void urn;
    const stopVisibility = subscribeVisibility((visible) => {
      if (!visible) stopHold();
    });
    return () => {
      stopVisibility();
      stopHold();
    };
  }, [urn, stopHold]);

  const onLikeDown = () => {
    if (disabled || isLocal || !isPageVisible()) return;
    triggeredRef.current = false;
    startRef.current = performance.now();
    const step = (now: number) => {
      const elapsed = now - startRef.current;
      const ratio = Math.min(1, elapsed / HOLD_MS);
      setHoldProgress(ratio);
      if (ratio >= 1) {
        triggeredRef.current = true;
        stopHold();
        void rpc('library.superlike', { urn, on: !flags.superliked }).catch(() => {});
        return;
      }
      rafRef.current = requestAnimationFrame(step);
    };
    rafRef.current = requestAnimationFrame(step);
  };

  const onLikeUp = () => {
    if (!startRef.current) return;
    const wasTriggered = triggeredRef.current;
    stopHold();
    if (!wasTriggered) {
      void rpc('library.like', { urn, on: !flags.liked }).catch(() => {});
    }
  };

  const onDislike = () => {
    if (disabled || isLocal) return;
    if (flags.disliked) {
      void rpc('library.set_disliked', { urn, on: false }).catch(() => {});
    } else {
      void rpc('library.dislike', { urn }).catch(() => {});
    }
  };

  const onAddPlaylist = () => {
    if (disabled || isLocal) return;
    void rpc('ui.open_playlist_picker', { urn }).catch(() => {});
    void rpc('tray.hide_popover').catch(() => {});
  };

  const blocked = disabled || isLocal;

  return (
    <div className="dk-react" data-ui="tray-reactions">
      <IconButton
        variant="key"
        size="md"
        active={flags.liked || flags.superliked}
        led={flags.liked || flags.superliked}
        holdProgress={holdProgress}
        disabled={blocked}
        aria-label={flags.superliked ? t('superlike') : t('like')}
        aria-pressed={flags.liked || flags.superliked}
        data-ui="like-button"
        icon={<HeartIcon size={14} filled={flags.liked || flags.superliked} />}
        onPointerDown={onLikeDown}
        onPointerUp={onLikeUp}
        onPointerLeave={stopHold}
        onPointerCancel={stopHold}
      />
      <IconButton
        variant="key"
        size="md"
        danger={flags.disliked}
        led={flags.disliked}
        disabled={blocked}
        aria-label={t('dislike')}
        aria-pressed={flags.disliked}
        icon={<DislikeIcon size={14} />}
        onClick={onDislike}
      />
      <IconButton
        variant="key"
        size="md"
        disabled={blocked}
        aria-label={t('addToPlaylist')}
        icon={<PlaylistAddIcon size={14} />}
        onClick={onAddPlaylist}
      />
    </div>
  );
});

export const DeckReactions = memo(function DeckReactions() {
  const t = useT();
  const connection = useConnectionStatus();
  const urn = useSlice('player.now', (now) => now?.track ?? null);

  if (!urn) {
    return (
      <div className="dk-react" data-ui="tray-reactions">
        <IconButton
          variant="key"
          size="md"
          disabled
          aria-label={t('like')}
          icon={<HeartIcon size={14} />}
        />
        <IconButton
          variant="key"
          size="md"
          disabled
          aria-label={t('dislike')}
          icon={<DislikeIcon size={14} />}
        />
        <IconButton
          variant="key"
          size="md"
          disabled
          aria-label={t('addToPlaylist')}
          icon={<PlaylistAddIcon size={14} />}
        />
      </div>
    );
  }

  return <DeckReactionsActive urn={urn} disabled={connection === 'disconnected'} />;
});
