import { memo, useState } from 'react';
import { ImageIcon } from '../../ui';

export const UploadThumb = memo(function UploadThumb({
  src,
  round = false,
}: {
  src: string;
  round?: boolean;
}) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  const broken = !src || brokenSrc === src;

  if (broken) {
    return (
      <span
        aria-hidden="true"
        className={round ? 'ch-up-thumb is-fallback is-round' : 'ch-up-thumb is-fallback'}
      >
        <ImageIcon size={15} />
      </span>
    );
  }

  return (
    <img
      src={src}
      alt=""
      draggable={false}
      decoding="async"
      onError={() => setBrokenSrc(src)}
      className={round ? 'ch-up-thumb is-round' : 'ch-up-thumb'}
    />
  );
});
