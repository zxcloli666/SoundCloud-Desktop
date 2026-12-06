import { type MouseEvent, memo, useCallback, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { HeartIcon, StarIcon } from '../ui';

const HOLD_MS = 500;

const LikeButton = memo(function LikeButton({
  urn,
  liked,
  superliked,
  unsuperlikeOnClick,
}: {
  urn: string;
  liked: boolean;
  superliked: boolean;
  unsuperlikeOnClick: boolean;
}) {
  const t = useT();
  const holdTimer = useRef<number | null>(null);
  const held = useRef(false);

  const clearHold = useCallback(() => {
    if (holdTimer.current !== null) {
      window.clearTimeout(holdTimer.current);
      holdTimer.current = null;
    }
  }, []);

  const onPointerDown = useCallback(
    (e: React.PointerEvent) => {
      if (e.button !== 0) return;
      e.stopPropagation();
      held.current = false;
      clearHold();
      holdTimer.current = window.setTimeout(() => {
        held.current = true;
        holdTimer.current = null;
        void rpc('library.superlike', { urn, on: !superliked }).catch(() => {});
      }, HOLD_MS);
    },
    [clearHold, superliked, urn],
  );

  const onClick = useCallback(
    (e: MouseEvent) => {
      e.stopPropagation();
      clearHold();
      if (held.current) {
        held.current = false;
        return;
      }
      if (unsuperlikeOnClick) {
        void rpc('library.superlike', { urn, on: false }).catch(() => {});
        return;
      }
      void rpc('library.like', { urn, on: !liked }).catch(() => {});
    },
    [clearHold, liked, unsuperlikeOnClick, urn],
  );

  const label = superliked ? t('superlike') : liked ? t('unlike') : t('like');
  const cls = ['lib-like', liked && 'is-liked', superliked && 'is-super'].filter(Boolean).join(' ');

  return (
    <button
      type="button"
      data-ui="like-button"
      aria-label={label}
      aria-pressed={liked || superliked}
      title={label}
      onPointerDown={onPointerDown}
      onPointerUp={clearHold}
      onPointerLeave={clearHold}
      onPointerCancel={clearHold}
      onClick={onClick}
      className={cls}
    >
      {superliked ? <StarIcon size={14} filled /> : <HeartIcon size={14} filled={liked} />}
    </button>
  );
});

const LiveLikeLeaf = memo(function LiveLikeLeaf({
  urn,
  initialLiked = false,
  initialSuperliked = false,
}: {
  urn: string;
  initialLiked?: boolean;
  initialSuperliked?: boolean;
}) {
  const fallback = (initialLiked ? 1 : 0) | (initialSuperliked ? 2 : 0);
  const state = useSlice(`reaction:${urn}`, (r) =>
    r ? (r.liked ? 1 : 0) | (r.superliked ? 2 : 0) : fallback,
  );
  return (
    <LikeButton
      urn={urn}
      liked={(state & 1) !== 0}
      superliked={(state & 2) !== 0}
      unsuperlikeOnClick={false}
    />
  );
});

export const RowLikeLeaf = memo(function RowLikeLeaf({
  urn,
  fixedLiked,
  fixedSuperliked,
  initialLiked,
  initialSuperliked,
}: {
  urn: string;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  initialLiked?: boolean;
  initialSuperliked?: boolean;
}) {
  if (fixedLiked !== undefined || fixedSuperliked !== undefined) {
    return (
      <LikeButton
        urn={urn}
        liked={fixedLiked ?? false}
        superliked={fixedSuperliked ?? false}
        unsuperlikeOnClick={Boolean(fixedSuperliked && fixedLiked === undefined)}
      />
    );
  }
  return (
    <LiveLikeLeaf urn={urn} initialLiked={initialLiked} initialSuperliked={initialSuperliked} />
  );
});
