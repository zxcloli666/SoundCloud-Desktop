import { memo } from 'react';
import { hideOnError } from './mediaUtils';

export const BlurImage = memo(function BlurImage({
  src,
  covered,
  holdMs = 0,
  zoom = 'is-zoom-lg',
}: {
  src: string | null | undefined;
  covered: boolean;
  holdMs?: number;
  zoom?: 'is-zoom-md' | 'is-zoom-lg';
}) {
  if (!src) return null;
  return (
    <img
      key={src}
      src={src}
      alt=""
      aria-hidden="true"
      draggable={false}
      onError={hideOnError}
      className={`ch-blur-img ${zoom}`}
      style={{
        visibility: covered ? 'hidden' : 'visible',
        transition: holdMs > 0 ? `visibility 0s linear ${holdMs}ms` : undefined,
      }}
    />
  );
});
