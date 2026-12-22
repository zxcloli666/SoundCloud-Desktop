import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryTrackItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  DislikeIcon,
  Empty,
  formatTime,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  Skeleton,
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
  const active = useSlice('player.now', (n) => n?.track === item.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.urn));
  const disliked = useSlice(`reaction:${item.urn}`, (r) => r?.disliked ?? true);
  const select = useRowSelect(selectionKey, item.urn);
  const cover = imageProxyUrl(item.cover_raw, 't200x200');

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', { source: 'dislikes', urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onToggle = useCallback(() => {
    void rpc('library.set_disliked', { urn: item.urn, on: !disliked }).catch(() => {});
  }, [disliked, item.urn]);

  const cls = ['lib-hrow', active && 'is-active', disliked && 'is-muted'].filter(Boolean).join(' ');

  return (
    <div
      data-ui="track-row"
      data-picked={select['data-picked']}
      onClickCapture={select.onClickCapture}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'library', selectionKey })}
      className={cls}
    >
      <button
        type="button"
        onClick={onPlay}
        data-ui="artwork"
        aria-label={playing ? t('pause') : t('play')}
        className="lib-hrow__art"
      >
        <SafeImg
          src={cover}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          className="lib-hrow__img"
          fallback={
            <span className="lib-hrow__fallback" aria-hidden="true">
              <MusicNoteIcon size={14} />
            </span>
          }
        />
        <span data-scheme="dark" className={playing ? 'lib-hrow__ov is-playing' : 'lib-hrow__ov'}>
          {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
        </span>
      </button>

      <div className="lib-hrow__info">
        <button
          type="button"
          data-ui="track-title"
          onClick={() => navigate(`/track/${encodeURIComponent(item.urn)}`)}
          className="lib-hrow__title"
        >
          {item.title}
        </button>
        <button
          type="button"
          data-ui="artist-name"
          onClick={() => {
            const route =
              item.artist_route ??
              (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);
            if (route) navigate(route);
          }}
          className="lib-hrow__artist"
        >
          {item.artist}
        </button>
      </div>

      <TrackRating rating={item.rating} hasVideo={item.has_video} />
      <span className="lib-trow__dur">{formatTime(item.duration_ms / 1000)}</span>
      <button
        type="button"
        aria-pressed={disliked}
        onClick={onToggle}
        className={disliked ? 'lib-dislike-btn is-on' : 'lib-dislike-btn'}
      >
        <DislikeIcon size={13} />
        <span>{disliked ? t('removeDislike') : t('dislike')}</span>
      </button>
    </div>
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
