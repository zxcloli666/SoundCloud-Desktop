import { memo, useState } from 'react';
import { usePageVisible } from '../../core';
import { useCalmMotion } from './mediaUtils';

export const MotionImage = memo(function MotionImage({
  src,
  cover,
}: {
  src: string;
  cover: boolean;
}) {
  const visible = usePageVisible();
  const calm = useCalmMotion();
  const [ready, setReady] = useState(false);

  if (!visible || calm) return null;

  return (
    <img
      key={src}
      src={src}
      alt=""
      aria-hidden="true"
      draggable={false}
      decoding="async"
      onLoad={() => setReady(true)}
      className={cover ? 'ch-motion-img is-cover' : 'ch-motion-img is-contain'}
      style={{ opacity: ready ? 1 : 0 }}
    />
  );
});
