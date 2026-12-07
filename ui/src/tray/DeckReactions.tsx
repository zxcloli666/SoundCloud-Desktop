import { memo, useCallback } from 'react';
import { rpc, useConnectionStatus, useSlice } from '../core';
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
import './DeckReactions.css';

const LOCAL_PREFIX = 'local:track:';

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

  const blocked = disabled || isLocal;

  const onTap = useCallback(() => {
    if (blocked) return;
    void rpc('library.like', { urn, on: !flags.liked }).catch(() => {});
  }, [blocked, flags.liked, urn]);

  const onSuperlike = useCallback(() => {
    if (blocked) return false;
    return rpc('library.superlike', { urn, on: !flags.superliked }).catch(() => false);
  }, [blocked, flags.superliked, urn]);

  const gesture = useHeartGesture({
    superliked: flags.superliked,
    disabled: blocked,
    onTap,
    onSuperlike,
  });

  const onDislike = () => {
    if (blocked) return;
    if (flags.disliked) {
      void rpc('library.set_disliked', { urn, on: false }).catch(() => {});
    } else {
      void rpc('library.dislike', { urn }).catch(() => {});
    }
  };

  const onAddPlaylist = () => {
    if (blocked) return;
    void rpc('ui.open_playlist_picker', { urn }).catch(() => {});
    void rpc('tray.hide_popover').catch(() => {});
  };

  return (
    <div className="dk-react" data-ui="tray-reactions">
      <IconButton
        variant="key"
        size="md"
        active={flags.liked || flags.superliked}
        led={flags.liked || flags.superliked}
        disabled={blocked}
        aria-label={heartLabel(t, flags.liked, flags.superliked)}
        aria-pressed={flags.liked || flags.superliked}
        title={heartTitle(t, flags.liked, flags.superliked)}
        data-ui="like-button"
        data-holding={gesture.holding ? 'true' : undefined}
        icon={
          <HoldHeart
            liked={flags.liked}
            superliked={flags.superliked}
            size={14}
            gesture={gesture}
          />
        }
        {...gesture.handlers}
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
