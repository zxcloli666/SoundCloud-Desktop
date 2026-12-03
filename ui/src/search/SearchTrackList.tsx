import { memo, useCallback } from 'react';
import type { SearchTrackItem } from '../core/gen/rpc';
import { Skeleton, VirtualList } from '../ui';
import { SearchTrackRow } from './SearchTrackRow';

const SKELETON_ROWS = 10;

export const SearchTrackList = memo(function SearchTrackList({
  tracks,
  loading,
  hasMore,
  fetchingMore,
  onMore,
}: {
  tracks: ReadonlyArray<SearchTrackItem>;
  loading: boolean;
  hasMore: boolean;
  fetchingMore: boolean;
  onMore: () => void;
}) {
  const skeleton = loading && tracks.length === 0;
  const getKey = useCallback((item: SearchTrackItem) => item.urn, []);
  const renderRow = useCallback(
    (item: SearchTrackItem, index: number) => <SearchTrackRow item={item} index={index} />,
    [],
  );

  const handleNearEnd = useCallback(() => {
    if (hasMore && !fetchingMore) onMore();
  }, [hasMore, fetchingMore, onMore]);

  return (
    <div className="sr-list-wrap">
      {skeleton ? (
        <div className="sr-list-sk" aria-hidden="true">
          {Array.from({ length: SKELETON_ROWS }, (_, i) => (
            <Skeleton key={i} width="100%" height={60} radius={14} />
          ))}
        </div>
      ) : (
        <VirtualList
          items={tracks}
          rowHeight={60}
          gap={4}
          overscan={6}
          initialCount={16}
          height="calc(100vh - 280px)"
          getKey={getKey}
          renderRow={renderRow}
          onNearEnd={handleNearEnd}
          className="sr-list-vlist"
        />
      )}
    </div>
  );
});
