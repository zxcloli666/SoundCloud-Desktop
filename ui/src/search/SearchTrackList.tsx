import { memo, useCallback, useRef } from 'react';
import { rpc } from '../core';
import type { SearchTrackItem } from '../core/gen/rpc';
import type { SelectionKey } from '../selection';
import { CollectionTrackRow, Skeleton, TrackRowColumns, VirtualList } from '../ui';

const SKELETON_ROWS = 10;

function hoverTrack(urn: string | null) {
  void rpc('ui.search_hover', { urn }).catch(() => {});
}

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
  const skeleton = loading && tracks.length === 0;
  const getKey = useCallback((item: SearchTrackItem) => item.urn, []);

  const tracksRef = useRef(tracks);
  tracksRef.current = tracks;

  const onPlay = useCallback((index: number) => {
    const urn = tracksRef.current[index]?.urn;
    if (urn) void rpc('ui.search_play_track', { source: 'tracks', urn }).catch(() => {});
  }, []);

  const renderRow = useCallback(
    (item: SearchTrackItem, index: number) => (
      <CollectionTrackRow
        item={item}
        index={index}
        selectionKey={selectionKey}
        menuSurface="search"
        showAddToPlaylist
        onPlay={onPlay}
        onHover={hoverTrack}
      />
    ),
    [onPlay, selectionKey],
  );

  const handleNearEnd = useCallback(() => {
    if (hasMore && !fetchingMore) onMore();
  }, [hasMore, fetchingMore, onMore]);

  return (
    <div className="sr-list-wrap">
      {skeleton ? (
        <div className="sr-list-sk" aria-hidden="true">
          {Array.from({ length: SKELETON_ROWS }, (_, i) => (
            <Skeleton key={i} width="100%" height={64} radius={14} />
          ))}
        </div>
      ) : (
        <>
          {tracks.length > 0 && <TrackRowColumns wideActs removable={false} />}
          <VirtualList
            items={tracks}
            rowHeight={64}
            gap={2}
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
