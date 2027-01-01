import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ReleaseFeedFilter } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ArrowLeftIcon,
  AudioLinesIcon,
  Button,
  CheckIcon,
  ListPlusIcon,
  PlayIcon,
  RefreshIcon,
  Skeleton,
  SparklesIcon,
} from '../ui';
import { FreshDropRow } from './FreshDrops';
import { ProfileGate } from './LibraryNotices';
import { ReleaseAlbumCard } from './ReleaseAlbumCard';
import './FreshDrops.css';
import './ReleasesPage.css';

const FILTERS: ReadonlyArray<{ id: ReleaseFeedFilter; label: MessageKey }> = [
  { id: 'all', label: 'libReleasesAll' },
  { id: 'albums', label: 'libReleasesAlbums' },
  { id: 'tracks', label: 'libReleasesTracks' },
  { id: 'unheard', label: 'libReleasesUnheard' },
];

export const ReleasesPage = memo(function ReleasesPage() {
  const t = useT();
  const hasUser = useSlice('ui.library_layout', (l) => Boolean(l?.username));
  const view = useSlice('ui.library_releases', (v) => v);
  const [queued, setQueued] = useState(false);

  useEffect(() => {
    void rpc('ui.library_mount', { mode: 'releases' }).catch(() => {});
    return () => {
      void rpc('ui.library_mount', { mode: 'none' }).catch(() => {});
    };
  }, []);

  const onFilter = useCallback((filter: ReleaseFeedFilter) => {
    void rpc('ui.library_set_releases_filter', { filter }).catch(() => {});
  }, []);

  const onRefresh = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'fresh' }).catch(() => {});
  }, []);

  const onPlayAll = useCallback(() => {
    void rpc('ui.library_play_all', { source: 'fresh', shuffle: false }).catch(() => {});
  }, []);

  const onQueue = useCallback(() => {
    void rpc('ui.library_queue_fresh').catch(() => {});
    setQueued(true);
    window.setTimeout(() => setQueued(false), 2200);
  }, []);

  const onMore = useCallback(() => {
    void rpc('ui.library_more_releases').catch(() => {});
  }, []);

  const filterCount = (id: ReleaseFeedFilter): number => {
    if (!view) return 0;
    switch (id) {
      case 'all':
        return view.total;
      case 'albums':
        return view.albums_count;
      case 'tracks':
        return view.tracks_count;
      case 'unheard':
        return view.unheard;
    }
  };

  const items = view?.items ?? [];
  const activeFilter = view?.filter ?? 'all';

  return (
    <ProfileScope id="library-releases-page">
      <div data-ui="page" data-page="library" className="lib-rel-page">
        <div className="lib-rel-inner">
          {!hasUser ? (
            <ProfileGate />
          ) : (
            <>
              <header className="lib-rel-head">
                <button
                  type="button"
                  onClick={() => navigate('/library')}
                  aria-label={t('back')}
                  data-ui="back"
                  className="lib-rel-back"
                >
                  <ArrowLeftIcon size={16} />
                </button>
                <span className="lib-fresh__icon" aria-hidden="true">
                  <SparklesIcon size={18} />
                </span>
                <h1 className="lib-rel-title">{t('libReleasesTitle')}</h1>
                {(view?.unheard ?? 0) > 0 && (
                  <span className="lib-fresh__count">{view?.unheard}</span>
                )}
                <button
                  type="button"
                  disabled={view?.fetching}
                  onClick={onRefresh}
                  title={t('homeRefresh')}
                  aria-label={t('homeRefresh')}
                  className="lib-fresh__icon-btn"
                >
                  <RefreshIcon size={14} />
                </button>
                <span className="lib-fresh__spacer" />
                {(view?.total ?? 0) > 0 && (
                  <div className="lib-fresh__acts">
                    <button type="button" onClick={onPlayAll} className="lib-fresh__play">
                      <PlayIcon size={12} />
                      <span>{t('homeReleasesPlayAll')}</span>
                    </button>
                    <button
                      type="button"
                      onClick={onQueue}
                      title={t('homeReleasesAddQueue')}
                      aria-label={t('homeReleasesAddQueue')}
                      className="lib-fresh__icon-btn"
                    >
                      {queued ? <CheckIcon size={14} /> : <ListPlusIcon size={14} />}
                    </button>
                  </div>
                )}
              </header>

              <div className="lib-rel-filters" role="tablist">
                {FILTERS.map((f) => {
                  const selected = activeFilter === f.id;
                  const count = filterCount(f.id);
                  return (
                    <button
                      key={f.id}
                      type="button"
                      role="tab"
                      aria-selected={selected}
                      onClick={() => onFilter(f.id)}
                      className={selected ? 'lib-rel-chip is-active' : 'lib-rel-chip'}
                    >
                      <span>{t(f.label)}</span>
                      {count > 0 && <span className="lib-rel-chip__count">{count}</span>}
                    </button>
                  );
                })}
              </div>

              {view?.loading && items.length === 0 ? (
                <div className="lib-rel-skels">
                  <Skeleton height={86} radius={18} />
                  <Skeleton height={64} radius={14} />
                  <Skeleton height={64} radius={14} />
                  <Skeleton height={64} radius={14} />
                </div>
              ) : items.length === 0 ? (
                <div className="lib-fresh__empty">
                  <span className="lib-fresh__empty-ico" aria-hidden="true">
                    <AudioLinesIcon size={22} />
                  </span>
                  <p className="lib-fresh__empty-txt">
                    {(view?.total ?? 0) > 0
                      ? t('libReleasesEmptyFilter')
                      : view?.has_followings
                        ? t('libFreshQuiet')
                        : t('libFreshEmpty')}
                  </p>
                </div>
              ) : (
                <div className="lib-rel-list">
                  {items.map((item) =>
                    item.kind === 'album' ? (
                      <ReleaseAlbumCard key={item.album.key} album={item.album} />
                    ) : (
                      <FreshDropRow key={item.track.urn} item={item.track} />
                    ),
                  )}
                </div>
              )}

              {view?.more && (
                <div className="lib-rel-more">
                  <Button
                    variant="default"
                    size="sm"
                    disabled={view.fetching_more}
                    onClick={onMore}
                  >
                    {t('libReleasesLoadMore')}
                  </Button>
                </div>
              )}
            </>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
