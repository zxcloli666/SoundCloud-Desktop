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
  const [readySrc, setReadySrc] = useState<string | null>(null);
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  if (!visible || calm || brokenSrc === src) return null;

  const ready = readySrc === src;

  return (
    <img
      key={src}
      src={src}
      alt=""
      aria-hidden="true"
      draggable={false}
      decoding="async"
      onLoad={() => setReadySrc(src)}
      onError={() => setBrokenSrc(src)}
      className={cover ? 'ch-motion-img is-cover' : 'ch-motion-img is-contain'}
      style={{ opacity: ready ? 1 : 0 }}
    />
  );
});
