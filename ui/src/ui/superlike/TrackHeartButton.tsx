import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { HoldHeart, heartLabel, heartTitle } from './HoldHeart';
import { useHeartGesture } from './useHeartGesture';
import { useLikeToggle } from './useLikeToggle';

export type TrackHeartButtonProps = {
  urn: string;
  size?: number;
  className?: string;
  likedClassName?: string;
  superClassName?: string;
  dataUi?: string;
  dataScheme?: 'dark' | 'white';
  stopPropagation?: boolean;
  disabled?: boolean;
  fixedLiked?: boolean;
  fixedSuperliked?: boolean;
  initialLiked?: boolean;
  initialSuperliked?: boolean;
  unsuperlikeOnClick?: boolean;
};

const TrackHeartCore = memo(function TrackHeartCore({
  urn,
  liked,
  superliked,
  size = 14,
  className = '',
  likedClassName = 'is-liked',
  superClassName = 'is-super',
  dataUi = 'like-button',
  dataScheme,
  stopPropagation = true,
  disabled = false,
  unsuperlikeOnClick = false,
}: {
  urn: string;
  liked: boolean;
  superliked: boolean;
  size?: number;
  className?: string;
  likedClassName?: string;
  superClassName?: string;
  dataUi?: string;
  dataScheme?: 'dark' | 'white';
  stopPropagation?: boolean;
  disabled?: boolean;
  unsuperlikeOnClick?: boolean;
}) {
  const t = useT();
  const { liked: shownLiked, toggle } = useLikeToggle(urn, liked);

  const onTap = useCallback(() => {
    if (unsuperlikeOnClick) {
      void rpc('ui.superlike_track', { urn, on: false }).catch(() => {});
      return;
    }
    toggle();
  }, [toggle, unsuperlikeOnClick, urn]);

  const onSuperlike = useCallback(
    () => rpc('ui.superlike_track', { urn, on: !superliked }).catch(() => false),
    [superliked, urn],
  );

  const gesture = useHeartGesture({
    superliked,
    disabled,
    stopPropagation,
    onTap,
    onSuperlike,
  });

  const label = heartLabel(t, shownLiked, superliked);
  const title = unsuperlikeOnClick
    ? t('homeRemoveSuperlike')
    : heartTitle(t, shownLiked, superliked);
  const cls = [
    className,
    superliked ? superClassName : shownLiked ? likedClassName : '',
    gesture.holding && 'is-holding',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <button
      type="button"
      data-ui={dataUi}
      data-scheme={dataScheme}
      data-holding={gesture.holding ? 'true' : undefined}
      disabled={disabled}
      aria-label={label}
      aria-pressed={shownLiked || superliked}
      title={title}
      className={cls}
      {...gesture.handlers}
    >
      <HoldHeart liked={shownLiked} superliked={superliked} size={size} gesture={gesture} />
    </button>
  );
});

const LiveTrackHeart = memo(function LiveTrackHeart(
  props: Omit<TrackHeartButtonProps, 'fixedLiked' | 'fixedSuperliked'>,
) {
  const { urn, initialLiked = false, initialSuperliked = false, ...rest } = props;
  const fallback = (initialLiked ? 1 : 0) | (initialSuperliked ? 2 : 0);
  const state = useSlice(`reaction:${urn}`, (r) =>
    r ? (r.liked ? 1 : 0) | (r.superliked ? 2 : 0) : fallback,
  );
  return (
    <TrackHeartCore urn={urn} liked={(state & 1) !== 0} superliked={(state & 2) !== 0} {...rest} />
  );
});

export const TrackHeartButton = memo(function TrackHeartButton(props: TrackHeartButtonProps) {
  const { fixedLiked, fixedSuperliked, unsuperlikeOnClick, ...rest } = props;
  if (fixedLiked !== undefined || fixedSuperliked !== undefined) {
    return (
      <TrackHeartCore
        {...rest}
        liked={fixedLiked ?? false}
        superliked={fixedSuperliked ?? false}
        unsuperlikeOnClick={
          unsuperlikeOnClick ?? Boolean(fixedSuperliked && fixedLiked === undefined)
        }
      />
    );
  }
  return <LiveTrackHeart {...rest} unsuperlikeOnClick={unsuperlikeOnClick} />;
});
