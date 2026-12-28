import { memo, useCallback } from 'react';
import { rpc } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { ColumnHandle, useListReorder, VirtualList } from '../../ui';
import { LOCAL_ROW_HEIGHT, LocalTrackRow } from './LocalTrackRow';
import '../OfflineList.css';
import '../OfflineRow.css';

const LocalTrackWindow = memo(function LocalTrackWindow({
  items,
  sortable,
  playlistId,
  onReorder,
}: {
  items: readonly string[];
  sortable: boolean;
  playlistId: string | null;
  onReorder: (from: number, to: number) => void;
}) {
  const reorder = useListReorder({
    enabled: sortable,
    itemCount: items.length,
    rowHeight: LOCAL_ROW_HEIGHT,
    onReorder,
  });

  const renderRow = useCallback(
    (urn: string, index: number) => (
      <LocalTrackRow
        urn={urn}
        index={index}
        sortable={sortable}
        dragging={reorder.draggingIndex === index}
        playlistId={playlistId}
        onPointerDownRow={sortable ? reorder.onRowPointerDown : undefined}
      />
    ),
    [playlistId, reorder.draggingIndex, reorder.onRowPointerDown, sortable],
  );

  const getKey = useCallback((urn: string) => urn, []);

  return (
    <ProfileScope id="local-track-window">
      <VirtualList
        items={items}
        rowHeight={LOCAL_ROW_HEIGHT}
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

export const LocalTrackList = memo(function LocalTrackList({
  items,
  sortable,
  playlistId,
  emptyLabel,
}: {
  items: readonly string[];
  sortable: boolean;
  playlistId: string | null;
  emptyLabel: string;
}) {
  const t = useT();

  const onReorder = useCallback(
    (from: number, to: number) => {
      if (from === to || from < 0 || to < 0) return;
      if (from >= items.length || to >= items.length) return;
      const next = items.slice();
      const [moved] = next.splice(from, 1);
      if (!moved) return;
      next.splice(to, 0, moved);
      const ids = next.map((urn) =>
        urn.startsWith('local:tracks:') ? urn.slice('local:tracks:'.length) : urn,
      );
      if (playlistId) {
        void rpc('local.playlist_reorder', { id: playlistId, track_ids: ids }).catch(() => {});
      } else {
        void rpc('local.reorder', { ids }).catch(() => {});
      }
    },
    [items, playlistId],
  );

  if (items.length === 0) {
    return <div className="off-empty-box">{emptyLabel}</div>;
  }

  return (
    <ProfileScope id="local-track-list">
      <section className="off-list">
        <div data-ui="track-columns" className="off-list__head">
          <span className="off-list__head-num">№</span>
          <span>{t('offListTrack')}</span>
          <span className="off-list__head-stamp">{t('locListFormat')}</span>
          <span className="off-list__head-right">
            <ColumnHandle id="size" />
            <span>{t('offListWeight')}</span>
          </span>
          <span className="off-list__head-right">
            <ColumnHandle id="time" />
            <span>{t('offListTime')}</span>
          </span>
        </div>
        <LocalTrackWindow
          items={items}
          sortable={sortable}
          playlistId={playlistId}
          onReorder={onReorder}
        />
      </section>
    </ProfileScope>
  );
});
