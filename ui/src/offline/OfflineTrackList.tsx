import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import type { SelectionKey } from '../selection';
import { ColumnHandle, useListReorder, VirtualList } from '../ui';
import { OFFLINE_ROW_HEIGHT, OfflineTrackRow } from './OfflineTrackRow';
import './OfflineList.css';
import './OfflineRow.css';

const EMPTY_URNS: string[] = [];

const OfflineTrackWindow = memo(function OfflineTrackWindow({
  items,
  selectionKey,
  sortable,
  likesSection,
}: {
  items: ReadonlyArray<string>;
  selectionKey?: SelectionKey | null;
  sortable: boolean;
  likesSection: boolean;
}) {
  const onReorder = useCallback(
    (from: number, to: number) => {
      if (from === to) return;
      const next = [...items];
      const [moved] = next.splice(from, 1);
      if (!moved) return;
      next.splice(to, 0, moved);
      void rpc('ui.offline_reorder', { urns: next }).catch(() => {});
    },
    [items],
  );

  const reorder = useListReorder({
    enabled: sortable,
    itemCount: items.length,
    rowHeight: OFFLINE_ROW_HEIGHT,
    onReorder,
  });

  const getKey = useCallback((urn: string) => urn, []);

  const renderRow = useCallback(
    (urn: string, index: number) => (
      <OfflineTrackRow
        urn={urn}
        index={index}
        selectionKey={selectionKey}
        sortable={sortable}
        dragging={reorder.draggingIndex === index}
        likesSection={likesSection}
        onPointerDownRow={sortable ? reorder.onRowPointerDown : undefined}
      />
    ),
    [likesSection, reorder.draggingIndex, reorder.onRowPointerDown, selectionKey, sortable],
  );

  return (
    <ProfileScope id="offline-virtual-window">
      <VirtualList
        items={items}
        rowHeight={OFFLINE_ROW_HEIGHT}
        overscan={8}
        initialCount={18}
        useMainScroll
        innerRef={reorder.innerRef}
        overlay={<div ref={reorder.lineRef} className="ui-vlist__drop-line" aria-hidden="true" />}
        getKey={getKey}
        renderRow={renderRow}
      />
    </ProfileScope>
  );
});

export const OfflineTrackList = memo(function OfflineTrackList() {
  const t = useT();
  const items = useSlice('ui.offline_list', (l) => l?.items ?? EMPTY_URNS);
  const selectionKey = useSlice('ui.offline_list', (l) => l?.selection_key ?? null);
  const sortable = useSlice('ui.offline_list', (l) => l?.sortable ?? false);
  const likesSection = useSlice('ui.offline_list', (l) => l?.likes_section ?? false);
  const section = useSlice('ui.offline_list', (l) => l?.section ?? 'likes');
  const hasQuery = useSlice('ui.offline_toolbar', (b) => Boolean(b?.query.trim()));

  if (items.length === 0) {
    const emptyText = hasQuery
      ? t('offSearchEmpty')
      : section === 'downloaded'
        ? t('offDownloadedEmpty')
        : section === 'likes'
          ? t('offLikesEmpty')
          : section === 'playlists'
            ? t('offPlaylistsEmpty')
            : t('offCachedEmpty');
    return <div className="off-empty-box">{emptyText}</div>;
  }

  return (
    <section className="off-list">
      <div data-ui="track-columns" className="off-list__head">
        <span className="off-list__head-num">№</span>
        <span>{t('offListTrack')}</span>
        <span className="off-list__head-stamp">{t('offListStamp')}</span>
        <span className="off-list__head-right">
          <ColumnHandle id="size" />
          <span>{t('offListWeight')}</span>
        </span>
        <span className="off-list__head-right">
          <ColumnHandle id="time" />
          <span>{t('offListTime')}</span>
        </span>
      </div>
      <OfflineTrackWindow
        items={items}
        selectionKey={selectionKey}
        sortable={sortable}
        likesSection={likesSection}
      />
    </section>
  );
});
