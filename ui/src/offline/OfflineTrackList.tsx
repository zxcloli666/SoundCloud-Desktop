import { memo, useCallback, useRef } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { VirtualList } from '../ui';
import { OFFLINE_ROW_HEIGHT, OfflineTrackRow } from './OfflineTrackRow';
import './OfflineList.css';
import './OfflineRow.css';

const EMPTY_URNS: string[] = [];

const OfflineTrackWindow = memo(function OfflineTrackWindow({
  items,
  sortable,
  likesSection,
}: {
  items: ReadonlyArray<string>;
  sortable: boolean;
  likesSection: boolean;
}) {
  const dragFromRef = useRef<number | null>(null);

  const onDragStartIndex = useCallback((index: number) => {
    dragFromRef.current = index;
  }, []);

  const onDropAtIndex = useCallback(
    (targetIndex: number) => {
      const from = dragFromRef.current;
      dragFromRef.current = null;
      if (from === null || from === targetIndex) return;
      const next = [...items];
      const [moved] = next.splice(from, 1);
      if (!moved) return;
      next.splice(targetIndex, 0, moved);
      void rpc('ui.offline_reorder', { urns: next }).catch(() => {});
    },
    [items],
  );

  const getKey = useCallback((urn: string) => urn, []);

  const renderRow = useCallback(
    (urn: string, index: number) => (
      <OfflineTrackRow
        urn={urn}
        index={index}
        sortable={sortable}
        likesSection={likesSection}
        onDragStartIndex={sortable ? onDragStartIndex : undefined}
        onDropAtIndex={sortable ? onDropAtIndex : undefined}
      />
    ),
    [likesSection, onDragStartIndex, onDropAtIndex, sortable],
  );

  return (
    <ProfileScope id="offline-virtual-window">
      <VirtualList
        items={items}
        rowHeight={OFFLINE_ROW_HEIGHT}
        overscan={8}
        initialCount={18}
        useMainScroll
        getKey={getKey}
        renderRow={renderRow}
      />
    </ProfileScope>
  );
});

export const OfflineTrackList = memo(function OfflineTrackList() {
  const t = useT();
  const items = useSlice('ui.offline_list', (l) => l?.items ?? EMPTY_URNS);
  const sortable = useSlice('ui.offline_list', (l) => l?.sortable ?? false);
  const likesSection = useSlice('ui.offline_list', (l) => l?.likesSection ?? false);
  const section = useSlice('ui.offline_list', (l) => l?.section ?? 'likes');
  const hasQuery = useSlice('ui.offline_toolbar', (b) => Boolean(b?.query.trim()));

  if (items.length === 0) {
    const emptyText = hasQuery
      ? t('offSearchEmpty')
      : section === 'likes'
        ? t('offLikesEmpty')
        : section === 'playlists'
          ? t('offPlaylistsEmpty')
          : t('offCachedEmpty');
    return <div className="off-empty-box">{emptyText}</div>;
  }

  return (
    <section className="off-list">
      <div className="off-list__head">
        <span className="off-list__head-num">№</span>
        <span>{t('offListTrack')}</span>
        <span className="off-list__head-stamp">{t('offListStamp')}</span>
        <span className="off-list__head-right">{t('offListWeight')}</span>
        <span className="off-list__head-right">{t('offListTime')}</span>
      </div>
      <OfflineTrackWindow items={items} sortable={sortable} likesSection={likesSection} />
    </section>
  );
});
