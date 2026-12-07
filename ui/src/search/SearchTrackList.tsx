import { memo, useCallback } from 'react';
import type { SearchTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import type { SelectionKey } from '../selection';
import { ClockIcon, ColumnHandle, HeadphonesIcon, HeartIcon, Skeleton, VirtualList } from '../ui';
import { SearchTrackRow } from './SearchTrackRow';

const SKELETON_ROWS = 10;

export const SearchTrackList = memo(function SearchTrackList({
  tracks,
  selectionKey,
  loading,
  hasMore,
  fetchingMore,
  onMore,
}: {
  tracks: ReadonlyArray<SearchTrackItem>;
  selectionKey?: SelectionKey | null;
  loading: boolean;
  hasMore: boolean;
  fetchingMore: boolean;
  onMore: () => void;
}) {
  const t = useT();
  const skeleton = loading && tracks.length === 0;
  const getKey = useCallback((item: SearchTrackItem) => item.urn, []);
  const renderRow = useCallback(
    (item: SearchTrackItem, index: number) => (
      <SearchTrackRow item={item} index={index} selectionKey={selectionKey} />
    ),
    [selectionKey],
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
        <>
          {tracks.length > 0 && (
            <div data-ui="track-columns" className="sr-cols">
              <span className="sr-cols__num">#</span>
              <span />
              <span>{t('libColTitle')}</span>
              <span className="ui-col-cell sr-cols__stat">
                <ColumnHandle id="plays" />
                <HeadphonesIcon size={12} />
              </span>
              <span className="ui-col-cell sr-cols__stat">
                <ColumnHandle id="likes" />
                <HeartIcon size={12} />
              </span>
              <span />
              <span className="sr-cols__dur">
                <ClockIcon size={12} />
              </span>
            </div>
          )}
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
        </>
      )}
    </div>
  );
});
