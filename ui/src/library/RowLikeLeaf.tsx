import { memo } from 'react';
import { TrackHeartButton } from '../ui';
import './LibraryCards.css';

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
  return (
    <TrackHeartButton
      urn={urn}
      size={14}
      className="lib-like"
      fixedLiked={fixedLiked}
      fixedSuperliked={fixedSuperliked}
      initialLiked={initialLiked}
      initialSuperliked={initialSuperliked}
    />
  );
});
