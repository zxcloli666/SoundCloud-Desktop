import { memo } from 'react';
import { ListMusicIcon, SafeImg } from '../../ui';

export const LocalPlaylistCover = memo(function LocalPlaylistCover({
  covers,
  variant,
}: {
  covers: readonly string[];
  variant: 'tile' | 'head';
}) {
  const cls = variant === 'head' ? 'loc-cov loc-cov--head' : 'loc-cov loc-cov--tile';

  if (covers.length === 0) {
    return (
      <div className={cls}>
        <div className="loc-cov__empty">
          <ListMusicIcon size={variant === 'head' ? 24 : 28} />
        </div>
      </div>
    );
  }

  if (covers.length < 4) {
    return (
      <div className={cls}>
        <SafeImg
          data-ui="artwork"
          src={covers[0]}
          alt=""
          loading="lazy"
          decoding="async"
          className="loc-cov__img"
          fallback={
            <div className="loc-cov__empty">
              <ListMusicIcon size={variant === 'head' ? 24 : 28} />
            </div>
          }
        />
      </div>
    );
  }

  return (
    <div className={cls}>
      <div className="loc-cov__grid">
        {covers.slice(0, 4).map((url) => (
          <SafeImg
            key={url}
            data-ui="artwork"
            src={url}
            alt=""
            loading="lazy"
            decoding="async"
            className="loc-cov__img"
            fallback={
              <div className="loc-cov__empty">
                <ListMusicIcon size={14} />
              </div>
            }
          />
        ))}
      </div>
    </div>
  );
});
