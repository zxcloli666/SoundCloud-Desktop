import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeShelfItem, HomeShelfKind, HomeShelfTab } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  CheckIcon,
  ChevronDownIcon,
  ChevronUpIcon,
  ListPlusIcon,
  PlayIcon,
  Shelf,
  Skeleton,
} from '../ui';
import {
  ArtistShelfCard,
  PlaylistShelfCard,
  ReleaseShelfCard,
  ReleaseTeaser,
  TrackShelfCard,
} from './ShelfCards';
import './HomeShelf.css';

const SHELF_CARD_WIDTH = 92;
const SHELF_GAP = 16;

const TABS: ReadonlyArray<{ id: HomeShelfTab; label: MessageKey }> = [
  { id: 'liked', label: 'homeTabLiked' },
  { id: 'superliked', label: 'homeTabSuperliked' },
  { id: 'releases', label: 'homeReleasesTitle' },
  { id: 'artists', label: 'homeTabArtists' },
  { id: 'playlists', label: 'homeTabPlaylists' },
  { id: 'history', label: 'homeTabHistory' },
];

const EMPTY_HINTS: Record<HomeShelfTab, MessageKey> = {
  liked: 'homeEmptyLiked',
  superliked: 'homeEmptySuperliked',
  releases: 'homeEmptyReleases',
  artists: 'homeEmptyArtists',
  playlists: 'homeEmptyPlaylists',
  history: 'homeEmptyHistory',
};

export const ReleaseActions = memo(function ReleaseActions({
  quiet = false,
  count,
}: {
  quiet?: boolean;
  count: number;
}) {
  const t = useT();
  const [queued, setQueued] = useState(false);

  const playAll = useCallback(() => {
    void rpc('ui.home_play_shelf', { shelf: 'releases' }).catch(() => {});
  }, []);

  const enqueue = useCallback(() => {
    void rpc('ui.home_queue_releases').catch(() => {});
    setQueued(true);
    window.setTimeout(() => setQueued(false), 2200);
  }, []);

  if (count <= 0) return null;

  return (
    <div className={quiet ? 'hs-rel-acts is-quiet' : 'hs-rel-acts'}>
      <button
        type="button"
        onClick={playAll}
        title={t('homeReleasesPlayAll')}
        aria-label={t('homeReleasesPlayAll')}
        className="hs-rel-play"
      >
        <PlayIcon size={quiet ? 10 : 12} />
        <span className="hs-rel-play__label">{t('homeReleasesPlayAll')}</span>
      </button>
      <button
        type="button"
        onClick={enqueue}
        title={t('homeReleasesAddQueue')}
        aria-label={t('homeReleasesAddQueue')}
        className="hs-rel-queue"
      >
        {queued ? <CheckIcon size={14} /> : <ListPlusIcon size={14} />}
      </button>
    </div>
  );
});

const ShelfTabs = memo(function ShelfTabs() {
  const t = useT();
  const tab = useSlice('ui.home_shelf', (s) => s?.tab ?? 'liked');
  const open = useSlice('ui.home_shelf', (s) => s?.open ?? true);
  const shelfUnheard = useSlice('ui.home_shelf', (s) => s?.unheard_releases ?? 0);
  const badgeCount = useSlice('ui.library_badge', (b) => b?.count ?? 0);
  const unheard = Math.max(shelfUnheard, badgeCount);
  const releasesCount = useSlice('ui.home_shelf', (s) => s?.releases_count ?? 0);

  const pickTab = (id: HomeShelfTab) => {
    void rpc('settings.desktop_patch', { home_shelf_tab: id, home_shelf_open: true }).catch(
      () => {},
    );
  };

  const toggleOpen = () => {
    void rpc('settings.desktop_patch', { home_shelf_open: !open }).catch(() => {});
  };

  return (
    <div className="hs-head">
      <div role="tablist" className="hs-tabs">
        {TABS.map(({ id, label }) => {
          const selected = tab === id && open;
          return (
            <button
              key={id}
              type="button"
              role="tab"
              data-ui="shelf-tab"
              aria-selected={tab === id}
              onClick={() => pickTab(id)}
              className={selected ? 'hs-tab is-active' : 'hs-tab'}
            >
              {t(label)}
              {id === 'releases' && unheard > 0 && (
                <span data-ui="shelf-tab-count" className="hs-tab__count">
                  {unheard > 99 ? '99+' : unheard}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <span className="hs-spacer" />
      <div
        data-ui="shelf-actions"
        className={open && tab === 'releases' ? 'hs-actions' : 'hs-actions is-hidden'}
      >
        <ReleaseActions quiet count={releasesCount} />
      </div>
      <button
        type="button"
        data-ui="shelf-toggle"
        aria-expanded={open}
        aria-label={open ? t('homeCollapse') : t('homeExpand')}
        title={open ? t('homeCollapse') : t('homeExpand')}
        onClick={toggleOpen}
        className="hs-toggle"
      >
        {open ? <ChevronUpIcon size={16} /> : <ChevronDownIcon size={16} />}
      </button>
    </div>
  );
});

const EMPTY_ITEMS: HomeShelfItem[] = [];

const ShelfBody = memo(function ShelfBody() {
  const t = useT();
  const shelf = useSlice('ui.home_shelf', (s) => s);
  const tab = shelf?.tab ?? 'liked';
  const items = shelf?.items ?? EMPTY_ITEMS;
  const more = shelf?.more ?? false;

  const onNearEnd = useCallback(() => {
    if (!more) return;
    void rpc('ui.home_more_shelf', { shelf: tab as HomeShelfKind }).catch(() => {});
  }, [more, tab]);

  const getKey = useCallback((item: HomeShelfItem) => item.key, []);

  const renderItem = useCallback(
    (item: HomeShelfItem) => {
      if (item.kind === 'release') {
        return <ReleaseShelfCard item={item} />;
      }
      if (item.kind === 'user') {
        return <ArtistShelfCard item={item} />;
      }
      if (item.kind === 'playlist') {
        return <PlaylistShelfCard item={item} />;
      }
      const removes = tab === 'liked' ? 'like' : tab === 'superliked' ? 'superlike' : undefined;
      return <TrackShelfCard item={item} shelf={tab as HomeShelfKind} removes={removes} />;
    },
    [tab],
  );

  if (shelf?.locked) return <ReleaseTeaser />;

  if (shelf?.error) {
    return (
      <div data-ui="sync-notice" className="hs-notice">
        <span>{t('homeLoadFailed')}</span>
        <button
          type="button"
          className="hs-notice__btn"
          onClick={() =>
            void rpc('ui.home_refresh_shelf', { shelf: tab as HomeShelfKind }).catch(() => {})
          }
        >
          {t('retry')}
        </button>
      </div>
    );
  }

  if (shelf?.loading && items.length === 0) {
    return (
      <div className="hs-skels" aria-hidden="true">
        {Array.from({ length: 10 }, (_, i) => (
          <div key={i} className="hs-skel">
            <Skeleton width={92} height={92} radius={11} />
            <Skeleton width={68} height={12} radius={4} />
          </div>
        ))}
      </div>
    );
  }

  if (items.length === 0) {
    return <p className="hs-empty">{t(EMPTY_HINTS[tab])}</p>;
  }

  return (
    <Shelf
      items={items}
      itemWidth={SHELF_CARD_WIDTH}
      gap={SHELF_GAP}
      getKey={getKey}
      renderItem={renderItem}
      prevLabel={t('homeScrollPrev')}
      nextLabel={t('homeScrollNext')}
      onNearEnd={more ? onNearEnd : undefined}
    />
  );
});

export const HomeShelf = memo(function HomeShelf() {
  const authenticated = useSlice('ui.home_layout', (l) => l?.authenticated ?? false);
  const open = useSlice('ui.home_shelf', (s) => s?.open ?? true);
  if (!authenticated) return null;

  return (
    <section data-ui="home-shelf" className="hs-root">
      <ShelfTabs />
      {open && <ShelfBody />}
    </section>
  );
});
