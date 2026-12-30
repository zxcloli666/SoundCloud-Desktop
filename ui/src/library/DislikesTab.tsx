import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import type { SelectionKey } from '../selection';
import {
  DislikeIcon,
  Empty,
  formatTime,
  Skeleton,
  TrackActivityRow,
  TrackRating,
  VirtualList,
} from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import './HistoryDislikes.css';

const EMPTY_TRACKS: LibraryTrackItem[] = [];

const DislikedTrackRow = memo(function DislikedTrackRow({
  item,
  selectionKey,
}: {
  item: LibraryTrackItem;
  selectionKey?: SelectionKey | null;
}) {
  const t = useT();
  const disliked = useSlice(`reaction:${item.urn}`, (r) => r?.disliked ?? true);

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'dislikes', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onToggle = useCallback(() => {
    void rpc('library.set_disliked', { urn: item.urn, on: !disliked }).catch(() => {});
  }, [disliked, item.urn]);

  return (
    <TrackActivityRow
      urn={item.urn}
      title={item.title}
      coverRaw={item.cover_raw}
      artist={item.artist}
      artistUrn={item.artist_urn}
      artistRoute={item.artist_route}
      selectionKey={selectionKey}
      menuSurface="library"
      muted={disliked}
      onPlay={onPlay}
    >
      <TrackRating rating={item.rating} hasVideo={item.has_video} />
      <span className="lib-hrow__dur">{formatTime(item.duration_ms / 1000)}</span>
      <button
        type="button"
        aria-pressed={disliked}
        onClick={onToggle}
        className={disliked ? 'lib-dislike-btn is-on' : 'lib-dislike-btn'}
      >
        <DislikeIcon size={13} />
        <span>{disliked ? t('removeDislike') : t('dislike')}</span>
      </button>
    </TrackActivityRow>
  );
});

export const DislikesTab = memo(function DislikesTab() {
  const t = useT();
  const tracks = useSlice('ui.library_collection', (c) => c?.tracks ?? EMPTY_TRACKS);
  const selectionKey = useSlice('ui.library_collection', (c) => c?.selection_key ?? null);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const filter = useSlice('ui.library_collection', (c) => c?.filter ?? '');
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.library_more', { section: 'dislikes' }).catch(() => {});
  }, [more]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  const getKey = useCallback((item: LibraryTrackItem) => item.urn, []);
  const renderRow = useCallback(
    (item: LibraryTrackItem) => <DislikedTrackRow item={item} selectionKey={selectionKey} />,
    [selectionKey],
  );

  if (loading && tracks.length === 0) {
    return (
      <div className="lib-list-skel">
        {Array.from({ length: 6 }, (_, i) => (
          <Skeleton key={i} height={58} radius={14} />
        ))}
      </div>
    );
  }

  if (tracks.length === 0) {
    if (filter.trim()) return <Empty compact title={t('libNoMatches')} />;
    if (notice) return <SyncNoticeCard notice={notice} onRetry={onRetry} />;
    return (
      <Empty
        compact
        icon={<DislikeIcon size={22} />}
        title={t('libDislikesEmpty')}
        hint={t('libDislikesHint')}
      />
    );
  }

  return (
    <div className="lib-list-wrap">
      <VirtualList
        items={tracks}
        rowHeight={62}
        gap={2}
        overscan={8}
        initialCount={16}
        useMainScroll
        getKey={getKey}
        renderRow={renderRow}
        onNearEnd={more ? onNearEnd : undefined}
        className="lib-vlist"
      />
    </div>
  );
});
