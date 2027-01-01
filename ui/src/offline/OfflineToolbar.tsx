import { memo, useRef, useState } from 'react';
import { rpc, useSlice, useSyncedInput } from '../core';
import type { OfflineFilterMode, OfflineSection, OfflineSortMode } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  CheckIcon,
  ChevronDownIcon,
  CloseIcon,
  Menu,
  MenuItem,
  PlayIcon,
  SearchIcon,
  ShuffleIcon,
} from '../ui';
import './OfflineToolbar.css';

const SORT_MODES: ReadonlyArray<OfflineSortMode> = [
  'custom',
  'recent',
  'title',
  'artist',
  'duration',
  'size',
];

const FILTER_MODES: ReadonlyArray<{ id: OfflineFilterMode; key: MessageKey }> = [
  { id: 'all', key: 'offFilterAll' },
  { id: 'cached', key: 'offFilterCached' },
  { id: 'missing', key: 'offFilterMissing' },
];

function sortLabelKey(mode: OfflineSortMode, section: OfflineSection): MessageKey {
  if (mode === 'custom') {
    if (section === 'likes') return 'offSortLiked';
    if (section === 'playlists') return 'offSortPlaylist';
    return 'offSortCustom';
  }
  switch (mode) {
    case 'recent':
      return 'offSortRecent';
    case 'title':
      return 'offSortTitle';
    case 'artist':
      return 'offSortArtist';
    case 'duration':
      return 'offSortDuration';
    case 'size':
      return 'offSortSize';
  }
}

export const OfflineToolbar = memo(function OfflineToolbar() {
  const t = useT();
  const bar = useSlice('ui.offline_toolbar', (s) => s);
  const openScope = useSlice('ui.offline_collections', (c) => c?.open_scope ?? null);
  const [sortOpen, setSortOpen] = useState(false);
  const sortRef = useRef<HTMLButtonElement | null>(null);

  const section = bar?.section ?? 'likes';
  const sort = bar?.sort ?? 'custom';
  const filter = bar?.filter ?? 'all';
  const remoteQuery = bar?.query ?? '';
  const {
    value: query,
    setValue: setQuery,
    commitNow: commitQuery,
  } = useSyncedInput(remoteQuery, (next) => {
    void rpc('ui.offline_set_query', { query: next }).catch(() => {});
  });
  const likesCount = bar?.likes_count ?? 0;
  const downloadedCount = bar?.downloaded_count ?? 0;
  const cachedCount = bar?.cached_count ?? 0;
  const playlistsCount = bar?.playlists_count ?? 0;
  const localCount = bar?.local_count ?? 0;
  const playableCount = bar?.playable_count ?? 0;

  const showFilter =
    section === 'likes' || section === 'local' || (section === 'playlists' && openScope !== null);

  const tab = (key: OfflineSection, label: string, count: number) => (
    <button
      key={key}
      type="button"
      data-ui="tab"
      data-active={section === key ? 'true' : undefined}
      onClick={() => void rpc('ui.offline_set_section', { section: key }).catch(() => {})}
      className={section === key ? 'off-tab is-active' : 'off-tab'}
    >
      <span>{label}</span>
      <span className="off-tab__count">{count}</span>
    </button>
  );

  return (
    <div className="off-bar">
      <div className="off-tabs" role="tablist">
        {tab('downloaded', t('offDownloadedTitle'), downloadedCount)}
        {tab('likes', t('offLikesTitle'), likesCount)}
        {tab('playlists', t('offPlaylistsTitle'), playlistsCount)}
        {tab('cached', t('offCachedTitle'), cachedCount)}
        {tab('local', t('locTab'), localCount)}
      </div>

      <button
        type="button"
        disabled={playableCount === 0}
        onClick={() => void rpc('ui.offline_play', { shuffle: false }).catch(() => {})}
        className="off-bar__play"
      >
        <PlayIcon size={12} />
        <span>{t('offPlayAll')}</span>
      </button>

      <button
        type="button"
        disabled={playableCount === 0}
        onClick={() => void rpc('ui.offline_play', { shuffle: true }).catch(() => {})}
        className="off-bar__btn"
      >
        <ShuffleIcon size={13} />
        <span>{t('offShuffle')}</span>
      </button>

      <div className="off-bar__spacer" />

      {showFilter && (
        <div className="off-filters">
          {FILTER_MODES.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => void rpc('ui.offline_set_filter', { filter: item.id }).catch(() => {})}
              className={filter === item.id ? 'off-filter is-active' : 'off-filter'}
            >
              {t(item.key)}
            </button>
          ))}
        </div>
      )}

      <label className="off-search">
        <SearchIcon size={13} />
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t('offSearchPlaceholder')}
          aria-label={t('offSearchPlaceholder')}
          className="off-search__input"
        />
        {query && (
          <button
            type="button"
            onClick={() => commitQuery('')}
            aria-label={t('clear')}
            className="off-search__clear"
          >
            <CloseIcon size={10} />
          </button>
        )}
      </label>

      <button
        ref={sortRef}
        type="button"
        onClick={() => setSortOpen((v) => !v)}
        className="off-sort-btn"
      >
        <span>{t('offSortLabel')} ·</span>
        <span className="off-sort-btn__val">{t(sortLabelKey(sort, section))}</span>
        <ChevronDownIcon size={11} />
      </button>

      <Menu
        open={sortOpen}
        anchorRef={sortRef}
        align="end"
        width={200}
        onClose={() => setSortOpen(false)}
      >
        {SORT_MODES.map((mode) => (
          <MenuItem
            key={mode}
            label={t(sortLabelKey(mode, section))}
            active={sort === mode}
            right={sort === mode ? <CheckIcon size={12} /> : undefined}
            onClick={() => {
              setSortOpen(false);
              void rpc('ui.offline_set_sort', { sort: mode }).catch(() => {});
            }}
          />
        ))}
      </Menu>
    </div>
  );
});
