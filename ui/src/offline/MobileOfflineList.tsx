import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import type { SelectionKey } from '../selection';
import {
  ArrowDownToLineIcon,
  DownloadIcon,
  formatTime,
  PauseIcon,
  PlayIcon,
  TrackActivityRow,
  VirtualList,
} from '../ui';
import { OfflineRowSubtitle } from './OfflineRowSubtitle';
import '../library/HistoryDislikes.css';
import './OfflineRow.css';
import './MobileOfflineList.css';

const EMPTY_URNS: string[] = [];

const MobileOfflineRow = memo(function MobileOfflineRow({
  urn,
  selectionKey,
}: {
  urn: string;
  selectionKey?: SelectionKey | null;
}) {
  const t = useT();
  const item = useSlice(`offline_track:${urn}`, (v) => v);

  const onActivate = useCallback(() => {
    if (!item) return;
    if (item.cached) {
      void rpc('ui.offline_play', { urn, shuffle: false }).catch(() => {});
    } else {
      void rpc('ui.offline_download_track', { urn }).catch(() => {});
    }
  }, [item, urn]);

  if (!item) return null;

  const duration = item.duration_ms > 0 ? formatTime(item.duration_ms / 1000) : '—';
  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  return (
    <TrackActivityRow
      urn={urn}
      title={item.title}
      coverRaw={item.artwork_raw ?? null}
      selectionKey={selectionKey}
      menuSurface="offline"
      subtitle={
        <OfflineRowSubtitle
          urn={urn}
          artist={item.artist}
          artistRoute={artistRoute}
          forging={item.forging}
        />
      }
      playLabel={(playing) =>
        item.cached ? (playing ? t('pause') : t('play')) : t('downloadTrack')
      }
      renderOverlay={(playing) =>
        !item.cached ? (
          <ArrowDownToLineIcon size={13} />
        ) : playing ? (
          <PauseIcon size={13} />
        ) : (
          <PlayIcon size={13} />
        )
      }
      onPlay={onActivate}
      onTitleClick={onActivate}
    >
      <RowLikeLeaf urn={urn} />
      <span className="lib-hrow__time">{duration}</span>
    </TrackActivityRow>
  );
});

export const MobileOfflineList = memo(function MobileOfflineList() {
  const t = useT();
  const items = useSlice('ui.offline_list', (l) => l?.items ?? EMPTY_URNS);
  const selectionKey = useSlice('ui.offline_list', (l) => l?.selection_key ?? null);

  const getKey = useCallback((urn: string) => urn, []);
  const renderRow = useCallback(
    (urn: string) => <MobileOfflineRow urn={urn} selectionKey={selectionKey} />,
    [selectionKey],
  );

  if (items.length === 0) {
    return (
      <ProfileScope id="mobile-offline-empty">
        <div data-ui="offline-empty" className="off-empty">
          <DownloadIcon size={36} />
          <p>{t('offDownloadedEmpty')}</p>
        </div>
      </ProfileScope>
    );
  }

  return (
    <div className="lib-list-wrap">
      <VirtualList
        items={items}
        rowHeight={62}
        gap={2}
        overscan={8}
        initialCount={16}
        useMainScroll
        getKey={getKey}
        renderRow={renderRow}
        className="lib-vlist"
      />
    </div>
  );
});
