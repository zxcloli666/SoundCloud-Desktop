import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { GalleryGrid } from './GalleryGrid';
import { GalleryEmpty, GalleryFailed, GalleryFooter, GalleryLoading } from './GalleryStates';

export const GalleryTab = memo(function GalleryTab({ convId }: { convId: string }) {
  const gallery = useSlice(`chat_gallery:${convId}`, (g) => g);

  const loadMore = useCallback(() => {
    void rpc('chat.gallery_more', { conv: convId }).catch(() => {});
  }, [convId]);

  const retryOpen = useCallback(() => {
    void rpc('chat.gallery_open', { conv: convId }).catch(() => {});
  }, [convId]);

  const items = gallery?.items ?? [];
  const loading = gallery?.loading ?? true;
  const loaded = gallery?.loaded ?? false;
  const more = gallery?.more ?? false;
  const stalled = gallery?.stalled ?? false;
  const hasError = Boolean(gallery?.error);

  return (
    <ProfileScope id="chat-gallery">
      <div data-ui="chat-gallery" className="ch-gal">
        {!loaded && loading && items.length === 0 ? (
          <GalleryLoading />
        ) : !loaded && hasError && items.length === 0 ? (
          <GalleryFailed onRetry={retryOpen} />
        ) : items.length === 0 ? (
          <GalleryEmpty more={more} loading={loading} onMore={loadMore} />
        ) : (
          <>
            <GalleryGrid
              convId={convId}
              items={items}
              onNearEnd={() => {
                if (more && !loading && !stalled && !hasError) loadMore();
              }}
            />
            <GalleryFooter
              more={more}
              loading={loading}
              stalled={stalled}
              error={hasError}
              onMore={loadMore}
            />
          </>
        )}
      </div>
    </ProfileScope>
  );
});
