import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryTrackItem, OrderTarget } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  ClockIcon,
  ColumnHandle,
  Empty,
  HeadphonesIcon,
  HeartIcon,
  Skeleton,
  useListReorder,
  VirtualList,
} from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import { LibraryTrackRow } from './LibraryTrackRow';
import './LikesTab.css';

const EMPTY_TRACKS: LibraryTrackItem[] = [];

export const TrackColumnsHeader = memo(function TrackColumnsHeader() {
  const t = useT();
  return (
    <div data-ui="track-columns" className="lib-cols">
      <span className="lib-cols__grip" />
      <span className="lib-cols__idx">#</span>
      <span className="lib-cols__art" />
      <span className="lib-cols__title">{t('libColTitle')}</span>
      <span className="ui-col-cell lib-cols__stat lib-cols__stat--plays">
        <ColumnHandle id="plays" />
        <HeadphonesIcon size={12} />
      </span>
      <span className="ui-col-cell lib-cols__stat lib-cols__stat--likes">
        <ColumnHandle id="likes" />
        <HeartIcon size={12} />
      </span>
      <span className="lib-cols__acts" />
      <span className="lib-cols__dur">
        <ClockIcon size={12} />
      </span>
    </div>
  );
});

export const LikesTab = memo(function LikesTab() {
  const t = useT();
  const tracks = useSlice('ui.library_collection', (c) => c?.tracks ?? EMPTY_TRACKS);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const filter = useSlice('ui.library_collection', (c) => c?.filter ?? '');
  const orderable = useSlice('ui.library_collection', (c) => c?.orderable ?? false);
  const selectionKey = useSlice('ui.library_collection', (c) => c?.selection_key ?? null);
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.library_more', { section: 'likes' }).catch(() => {});
  }, [more]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  const onReorder = useCallback(
    (from: number, to: number) => {
      const moved = tracks[from];
      if (!moved || from === to) return;
      let target: OrderTarget;
      if (to <= 0) {
        target = { to: 'top' };
      } else {
        const anchor = to > from ? tracks[to] : tracks[to - 1];
        if (!anchor) return;
        target = { to: 'after', urn: anchor.urn };
      }
      void rpc('ui.library_reorder', {
        section: 'likes',
        urn: moved.urn,
        target,
      }).catch(() => {});
    },
    [tracks],
  );

  const reorder = useListReorder({
    enabled: orderable,
    itemCount: tracks.length,
    rowHeight: 62,
    gap: 2,
    onReorder,
  });

  const getKey = useCallback((item: LibraryTrackItem) => item.urn, []);

  const renderRow = useCallback(
    (item: LibraryTrackItem, index: number) => (
      <LibraryTrackRow
        item={item}
        index={index}
        source="likes"
        selectionKey={selectionKey}
        orderSection="likes"
        orderable={orderable}
        dragging={reorder.draggingIndex === index}
        fixedLiked
        fixedSuperliked={item.superliked}
        onPointerDownRow={orderable ? reorder.onRowPointerDown : undefined}
      />
    ),
    [orderable, reorder.draggingIndex, reorder.onRowPointerDown, selectionKey],
  );

  if (loading && tracks.length === 0) {
    return (
      <div className="lib-list-skel">
        {Array.from({ length: 8 }, (_, i) => (
          <Skeleton key={i} height={58} radius={14} />
        ))}
      </div>
    );
  }

  if (tracks.length === 0) {
    if (filter.trim()) {
      return <Empty compact title={more ? `${t('libFilter')}...` : t('libNoMatches')} />;
    }
    if (notice) {
      return <SyncNoticeCard notice={notice} ownedByMe scope="likes" onRetry={onRetry} />;
    }
    return <Empty compact icon={<HeartIcon size={22} />} title={t('libNoLikedTracks')} />;
  }

  return (
    <div className="lib-list-wrap">
      <TrackColumnsHeader />
      <VirtualList
        items={tracks}
        rowHeight={62}
        gap={2}
        overscan={8}
        initialCount={16}
        useMainScroll
        innerRef={reorder.innerRef}
        overlay={<div ref={reorder.lineRef} className="ui-vlist__drop-line" aria-hidden="true" />}
        getKey={getKey}
        renderRow={renderRow}
        onNearEnd={more ? onNearEnd : undefined}
        className="lib-vlist"
      />
    </div>
  );
});
