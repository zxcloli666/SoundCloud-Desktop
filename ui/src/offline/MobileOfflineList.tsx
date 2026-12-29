import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { RowMenuButton } from '../menu';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  ArrowDownToLineIcon,
  DownloadedMark,
  DownloadIcon,
  formatTime,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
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
  const playState = useSlice('player.now', (n) => (n?.track !== urn ? 0 : n.playing ? 2 : 1));
  const select = useRowSelect(selectionKey, urn);

  if (!item) return null;

  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(item.artwork_raw ?? null, 't200x200');
  const duration = item.duration_ms > 0 ? formatTime(item.duration_ms / 1000) : '—';
  const onPlay = () => void rpc('ui.offline_play', { urn, shuffle: false }).catch(() => {});
  const onDownload = () => void rpc('ui.offline_download_track', { urn }).catch(() => {});
  const onActivate = item.cached ? onPlay : onDownload;
  const artistRoute =
    item.artist_route ?? (item.artist_urn ? `/user/${encodeURIComponent(item.artist_urn)}` : null);

  return (
    <div
      data-ui="track-row"
      data-picked={select['data-picked']}
      onClickCapture={select.onClickCapture}
      className={active ? 'lib-hrow is-active' : 'lib-hrow'}
    >
      <button
        type="button"
        onClick={onActivate}
        data-ui="artwork"
        aria-label={item.cached ? (playing ? t('pause') : t('play')) : t('downloadTrack')}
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
          {!item.cached ? (
            <ArrowDownToLineIcon size={13} />
          ) : playing ? (
            <PauseIcon size={13} />
          ) : (
            <PlayIcon size={13} />
          )}
        </span>
      </button>

      <div className="lib-hrow__info">
        <div className="lib-hrow__head">
          <button
            type="button"
            data-ui="track-title"
            onClick={() => navigate(`/track/${encodeURIComponent(urn)}`)}
            className="lib-hrow__title"
          >
            {item.title}
          </button>
          <DownloadedMark urn={urn} className="lib-hrow__dl" />
        </div>
        <OfflineRowSubtitle
          urn={urn}
          artist={item.artist}
          artistRoute={artistRoute}
          forging={item.forging}
        />
      </div>

      <RowLikeLeaf urn={urn} />
      <span className="lib-hrow__time">{duration}</span>
      <RowMenuButton
        className="lib-hrow__more"
        urn={urn}
        surface="offline"
        selectionKey={selectionKey}
      />
    </div>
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
