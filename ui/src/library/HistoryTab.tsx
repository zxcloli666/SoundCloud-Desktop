import { memo, useCallback, useMemo, useState } from 'react';
import { rpc, useMobileUi, useSlice } from '../core';
import type { LibraryHistoryItem } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { openTrackMenu, RowMenuButton } from '../menu';
import { Link, navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  Button,
  ChartBarIcon,
  ClockIcon,
  ColumnHandle,
  DownloadedMark,
  Empty,
  imageProxyUrl,
  Modal,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  Skeleton,
  TrashIcon,
  VirtualList,
} from '../ui';
import { SyncNoticeCard } from './LibraryNotices';
import { RowLikeLeaf } from './RowLikeLeaf';
import './HistoryDislikes.css';

const EMPTY_HISTORY: LibraryHistoryItem[] = [];

type HistRow =
  | { kind: 'header'; key: string; label: string }
  | { kind: 'entry'; key: string; item: LibraryHistoryItem };

function dateGroupLabel(iso: string, lang: string, today: string, yesterday: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  const now = new Date();
  const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startEntry = new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
  const diffDays = Math.round((startToday - startEntry) / 86_400_000);
  if (diffDays === 0) return today;
  if (diffDays === 1) return yesterday;
  try {
    return new Intl.DateTimeFormat(lang, {
      day: 'numeric',
      month: 'long',
      year: date.getFullYear() === now.getFullYear() ? undefined : 'numeric',
    }).format(date);
  } catch {
    return date.toLocaleDateString();
  }
}

const HistoryEntryRow = memo(function HistoryEntryRow({
  item,
  selectionKey,
}: {
  item: LibraryHistoryItem;
  selectionKey?: SelectionKey | null;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const active = useSlice('player.now', (n) => n?.track === item.track_urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === item.track_urn));
  const select = useRowSelect(selectionKey, item.track_urn);
  const cover = imageProxyUrl(item.cover_raw, 't200x200');
  const time = useMemo(() => {
    const d = new Date(item.played_at);
    return Number.isNaN(d.getTime())
      ? ''
      : d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }, [item.played_at]);

  const onPlay = useCallback(() => {
    void rpc('ui.library_play_track', {
      source: 'history',
      urn: item.track_urn,
      row_id: item.id,
    }).catch(() => {});
  }, [item.id, item.track_urn]);

  return (
    <div
      data-ui="track-row"
      data-picked={select['data-picked']}
      onClickCapture={select.onClickCapture}
      onContextMenu={
        mobile
          ? undefined
          : (e) => openTrackMenu(e, { urn: item.track_urn, surface: 'library', selectionKey })
      }
      className={active ? 'lib-hrow is-active' : 'lib-hrow'}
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
        <div className="lib-hrow__head">
          <button
            type="button"
            data-ui="track-title"
            onClick={() => {
              if (mobile) onPlay();
              else navigate(`/track/${encodeURIComponent(item.track_urn)}`);
            }}
            className="lib-hrow__title"
          >
            {item.title}
          </button>
          <DownloadedMark urn={item.track_urn} className="lib-hrow__dl" />
        </div>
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

      <RowLikeLeaf urn={item.track_urn} />
      <span className="lib-hrow__time">{time}</span>
      {mobile && (
        <RowMenuButton
          className="lib-hrow__more"
          urn={item.track_urn}
          surface="library"
          selectionKey={selectionKey}
        />
      )}
    </div>
  );
});

export const HistoryTab = memo(function HistoryTab() {
  const t = useT();
  const lang = useLang();
  const entries = useSlice('ui.library_collection', (c) => c?.history ?? EMPTY_HISTORY);
  const selectionKey = useSlice('ui.library_collection', (c) => c?.selection_key ?? null);
  const loading = useSlice('ui.library_collection', (c) => c?.loading ?? false);
  const more = useSlice('ui.library_collection', (c) => c?.more ?? false);
  const notice = useSlice('ui.library_collection', (c) => c?.notice ?? null);
  const [confirmClear, setConfirmClear] = useState(false);
  const [clearing, setClearing] = useState(false);

  const today = t('libToday');
  const yesterday = t('libYesterday');

  const rows = useMemo<HistRow[]>(() => {
    const out: HistRow[] = [];
    let current = '';
    for (const item of entries) {
      const label = dateGroupLabel(item.played_at, lang, today, yesterday);
      if (label && label !== current) {
        current = label;
        out.push({ kind: 'header', key: `h:${label}`, label });
      }
      out.push({ kind: 'entry', key: item.id, item });
    }
    return out;
  }, [entries, lang, today, yesterday]);

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.library_more', { section: 'history' }).catch(() => {});
  }, [more]);

  const onRetry = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'collection' }).catch(() => {});
  }, []);

  const onClear = useCallback(() => {
    setClearing(true);
    void rpc('library.clear_history')
      .catch(() => {})
      .finally(() => {
        setClearing(false);
        setConfirmClear(false);
      });
  }, []);

  const getKey = useCallback((row: HistRow) => row.key, []);
  const renderRow = useCallback(
    (row: HistRow) =>
      row.kind === 'header' ? (
        <div className="lib-hhead">
          <span className="lib-hhead__label">{row.label}</span>
        </div>
      ) : (
        <HistoryEntryRow item={row.item} selectionKey={selectionKey} />
      ),
    [selectionKey],
  );

  if (loading && entries.length === 0) {
    return (
      <div className="lib-list-skel">
        {Array.from({ length: 8 }, (_, i) => (
          <Skeleton key={i} height={58} radius={14} />
        ))}
      </div>
    );
  }

  if (entries.length === 0) {
    if (notice) return <SyncNoticeCard notice={notice} onRetry={onRetry} />;
    return <Empty compact icon={<ClockIcon size={22} />} title={t('libHistoryEmpty')} />;
  }

  return (
    <div className="lib-list-wrap">
      <div className="lib-htoolbar">
        <Link to="/library/stats" className="lib-hpill">
          <ChartBarIcon size={14} />
          <span>{t('libStatsOpen')}</span>
        </Link>
        <button
          type="button"
          onClick={() => setConfirmClear(true)}
          className="lib-hpill lib-hpill--danger"
        >
          <TrashIcon size={13} />
          <span>{t('libClearHistory')}</span>
        </button>
      </div>

      <div data-ui="track-columns" className="lib-hcols">
        <span className="lib-hcols__grow">{t('libColTitle')}</span>
        <span className="ui-col-cell lib-hcols__time">
          <ColumnHandle id="time" />
          <span>{t('libColTime')}</span>
        </span>
      </div>

      <VirtualList
        items={rows}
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

      <Modal
        open={confirmClear}
        title={t('libClearHistoryTitle')}
        subtitle={t('libClearHistoryDesc')}
        closeLabel={t('close')}
        onClose={() => setConfirmClear(false)}
        footer={
          <>
            <Button size="sm" onClick={() => setConfirmClear(false)}>
              {t('cancel')}
            </Button>
            <Button size="sm" variant="warn" disabled={clearing} onClick={onClear}>
              {t('libClearHistory')}
            </Button>
          </>
        }
      >
        <div />
      </Modal>
    </div>
  );
});
