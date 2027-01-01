import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useMobileUi, useSlice, useSyncedInput } from '../core';
import type { LibrarySyncNotice, PlaylistNoticeView, TrackSort } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { SyncNoticeCard } from '../library/LibraryNotices';
import { WaitStrip } from '../sync-wait';
import {
  ArrowUpDownIcon,
  Button,
  CheckIcon,
  CloseIcon,
  CollectionTrackList,
  Empty,
  GenreFilterBar,
  Menu,
  MenuItem,
  MusicNoteIcon,
  SearchIcon,
} from '../ui';
import './PlaylistTrackSection.css';

const SORT_OPTIONS: ReadonlyArray<{ value: TrackSort; label: MessageKey }> = [
  { value: 'default', label: 'plSortDefault' },
  { value: 'reverse', label: 'plSortReverse' },
  { value: 'released', label: 'plSortReleased' },
  { value: 'plays', label: 'plSortPlays' },
  { value: 'likes', label: 'plSortLikes' },
  { value: 'reposts', label: 'plSortReposts' },
  { value: 'title', label: 'plSortTitle' },
  { value: 'artist', label: 'plSortArtist' },
  { value: 'duration', label: 'plSortDuration' },
];

function asLibNotice(notice: PlaylistNoticeView): LibrarySyncNotice {
  return {
    kind:
      notice.kind === 'stalled'
        ? 'stalled'
        : notice.kind === 'refused'
          ? 'refused'
          : notice.kind === 'failed'
            ? 'failed'
            : 'syncing',
    waiting: notice.waiting,
    lane: notice.lane,
    ahead: notice.ahead,
    eta_seconds: notice.eta_seconds,
    error_code: notice.error_code,
    queued_since: notice.queued_since,
    waiting_since: notice.waiting_since,
    long_at: notice.long_at,
    retry_at: notice.retry_at,
    wait_at: notice.wait_at,
    synced_items: notice.synced_items,
  };
}

function NoticeBanner({ notice }: { notice: PlaylistNoticeView }) {
  const t = useT();
  const retry = () => void rpc('ui.playlist_retry', { scope: 'tracks' }).catch(() => {});

  if (notice.kind === 'syncing' || notice.kind === 'stalled') {
    const lib = asLibNotice(notice);
    if (notice.shown > 0) {
      return (
        <WaitStrip
          kind={notice.kind}
          notice={lib}
          scope="tracks"
          icon={<MusicNoteIcon size={16} />}
          title={t('plTheSequence')}
          lead
        />
      );
    }
    return <SyncNoticeCard notice={lib} ownedByMe={notice.owned} scope="tracks" onRetry={retry} />;
  }

  if (notice.kind === 'refused' || notice.kind === 'failed') {
    return (
      <SyncNoticeCard
        notice={asLibNotice(notice)}
        ownedByMe={notice.owned}
        scope="tracks"
        onRetry={retry}
      />
    );
  }

  if (notice.kind === 'unavailable') {
    return (
      <div className="pl-notice is-muted">
        <span className="pl-notice__msg">{t('plTracksUnavailable')}</span>
      </div>
    );
  }

  return (
    <div className="pl-notice is-muted">
      <span className="pl-notice__msg">
        {t('plPartialTracks', { shown: notice.shown, total: notice.total })}
      </span>
    </div>
  );
}

export const PlaylistTrackSection = memo(function PlaylistTrackSection() {
  const t = useT();
  const mobile = useMobileUi();
  const view = useSlice('ui.playlist_tracks', (s) => s);
  const {
    value: query,
    setValue: setQuery,
    commitNow: commitQuery,
  } = useSyncedInput(view?.query ?? '', (next) => {
    void rpc('ui.playlist_set_query', { query: next }).catch(() => {});
  });
  const [sortOpen, setSortOpen] = useState(false);
  const [savingOrder, setSavingOrder] = useState(false);
  const sortRef = useRef<HTMLButtonElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.code === 'KeyF') {
        e.preventDefault();
        inputRef.current?.focus();
        inputRef.current?.select();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const onPlay = useCallback((index: number) => {
    void rpc('ui.playlist_play_track', { index }).catch(() => {});
  }, []);

  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.playlist_hover', { urn: urn ?? undefined }).catch(() => {});
  }, []);

  const onMove = useCallback((from: number, to: number) => {
    void rpc('ui.playlist_move_track', { from, to }).catch(() => {});
  }, []);

  const onRemove = useCallback((trackUrn: string) => {
    void rpc('ui.playlist_remove_track', { track_urn: trackUrn }).catch(() => {});
  }, []);

  const onNearEnd = useCallback(() => {
    void rpc('ui.playlist_more').catch(() => {});
  }, []);

  const onSaveOrder = useCallback(async () => {
    setSavingOrder(true);
    try {
      await rpc('ui.playlist_save_sort');
    } catch {
    } finally {
      setSavingOrder(false);
    }
  }, []);

  const onGenresChange = useCallback((next: string[]) => {
    void rpc('ui.playlist_set_genres', { genres: next }).catch(() => {});
  }, []);

  if (!view) return null;

  const trimmed = view.query.trim();
  const hasFilter = trimmed.length > 0 || (view.genres?.length ?? 0) > 0;
  const countLabel = hasFilter
    ? t('plFindCount', { count: view.tracks.length, total: view.total_loaded })
    : String(view.tracks.length);

  const currentSortLabel =
    SORT_OPTIONS.find((opt) => opt.value === view.sort)?.label ?? 'plSortDefault';

  const headerRight = (
    <div className="pl-tracks-controls">
      {!mobile && (
        <div className="pl-filter">
          <span className="pl-filter__icon" aria-hidden="true">
            <SearchIcon size={13} />
          </span>
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t('plFind')}
            aria-label={t('plFind')}
            className="pl-filter__input"
            onKeyDown={(e) => {
              if (e.code === 'Escape') {
                e.stopPropagation();
                if (query) {
                  commitQuery('');
                } else {
                  inputRef.current?.blur();
                }
              }
            }}
          />
          {view.searching ? (
            <span className="ui-save-spin" aria-hidden="true" />
          ) : (
            query && (
              <button
                type="button"
                aria-label={t('plFindClear')}
                className="pl-filter__clear"
                onClick={() => commitQuery('')}
              >
                <CloseIcon size={11} />
              </button>
            )
          )}
        </div>
      )}

      {view.can_save_order && (
        <Button
          variant="primary"
          size="sm"
          title={t('plSortSaveOrderHint')}
          disabled={savingOrder}
          onClick={() => void onSaveOrder()}
        >
          {savingOrder ? t('plSaving') : t('plSortSaveOrder')}
        </Button>
      )}

      <button
        ref={sortRef}
        type="button"
        className="pl-sort-btn"
        aria-haspopup="menu"
        aria-expanded={sortOpen}
        onClick={() => setSortOpen((v) => !v)}
      >
        <ArrowUpDownIcon size={13} />
        <span>{t(currentSortLabel)}</span>
      </button>

      <Menu
        open={sortOpen}
        anchorRef={sortRef}
        align="end"
        width={196}
        ariaLabel={t('plSortLabel')}
        onClose={() => setSortOpen(false)}
      >
        {SORT_OPTIONS.map((opt) => (
          <MenuItem
            key={opt.value}
            label={t(opt.label)}
            active={view.sort === opt.value}
            right={view.sort === opt.value ? <CheckIcon size={13} /> : undefined}
            onClick={() => {
              setSortOpen(false);
              void rpc('ui.playlist_set_sort', { sort: opt.value }).catch(() => {});
            }}
          />
        ))}
      </Menu>
    </div>
  );

  const empty = view.loading ? (
    <div className="pl-tracks-loading">
      <span className="ui-save-spin" aria-hidden="true" />
    </div>
  ) : trimmed ? (
    <Empty
      icon={<SearchIcon size={22} />}
      title={t('plFindNoMatches', { query: trimmed })}
      actionLabel={t('plFindClear')}
      onAction={() => void rpc('ui.playlist_set_query', { query: '' }).catch(() => {})}
    />
  ) : (
    <Empty icon={<MusicNoteIcon size={22} />} title={t('plEmptyCrate')} />
  );

  return (
    <div className="pl-tracks-wrap" data-ui="playlist-tracks">
      {view.notice && <NoticeBanner notice={view.notice} />}
      <GenreFilterBar
        selected={view.genres ?? []}
        available={view.available_genres ?? []}
        onChange={onGenresChange}
      />
      <CollectionTrackList
        title={t('plTheSequence')}
        countLabel={countLabel}
        headerRight={headerRight}
        tracks={view.tracks}
        selectionKey={view.selection_key}
        playlistUrn={view.urn}
        reorderable={view.reorderable}
        showGenreBar
        showAddToPlaylist
        onPlay={onPlay}
        onHover={onHover}
        onMove={view.reorderable ? onMove : undefined}
        onRemove={view.is_owner ? onRemove : undefined}
        onNearEnd={view.more ? onNearEnd : undefined}
        fetchingMore={view.fetching_more}
        empty={empty}
      />
    </div>
  );
});
