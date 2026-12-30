import { memo, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { SearchResultKind } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { CloudIcon, DatabaseIcon, Empty } from '../ui';
import { CollectionList } from './CollectionList';
import { EntityStrip } from './EntityStrip';
import { LyricsRow } from './LyricsRow';
import { SoundCloudResultsView, VibeResultsView } from './SearchAltModes';
import { SearchError, SectionError, StripSkeleton } from './SearchState';
import { SearchTrackList } from './SearchTrackList';
import { SearchWall } from './SearchWall';
import './SearchResults.css';

const KINDS: ReadonlyArray<{ id: SearchResultKind; label: MessageKey }> = [
  { id: 'tracks', label: 'searchTracks' },
  { id: 'albums', label: 'searchAlbums' },
  { id: 'playlists', label: 'searchPlaylists' },
  { id: 'artists', label: 'searchArtists' },
];

const ResultKindTabs = memo(function ResultKindTabs({ active }: { active: SearchResultKind }) {
  const t = useT();
  return (
    <div className="sr-kinds-wrap">
      <div role="tablist" data-ui="search-kinds" className="sr-pill-group">
        {KINDS.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            role="tab"
            data-ui="tab"
            aria-selected={active === id}
            className="sr-pill-seg"
            onClick={() => void rpc('ui.search_set_kind', { kind: id }).catch(() => {})}
          >
            {t(label)}
          </button>
        ))}
      </div>
    </div>
  );
});

const CatalogStripsSection = memo(function CatalogStripsSection({
  artistsOnly,
}: {
  artistsOnly: boolean;
}) {
  const t = useT();
  const data = useSlice('ui.search_strips', (s) => s);
  if (!data) return null;

  if (artistsOnly) {
    return (
      <div className="sr-chips-wrap">
        {data.error && data.performer_chips.length === 0 ? (
          <SectionError
            onRetry={() => void rpc('ui.search_retry', { scope: 'strips' }).catch(() => {})}
          />
        ) : data.loading && data.performer_chips.length === 0 ? (
          <StripSkeleton />
        ) : data.performer_chips.length > 0 ? (
          <EntityStrip items={data.performer_chips} label={t('searchArtists')} query={data.query} />
        ) : (
          <div className="sr-state-wrap">
            <Empty
              icon={<DatabaseIcon size={24} />}
              title={t('searchCatalogEmptyTitle', { query: data.query })}
              hint={t('searchCatalogEmptyBody')}
            />
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="sr-chips-wrap">
      {data.chips.length > 0 ? (
        <EntityStrip items={data.chips} query={data.query} />
      ) : (
        data.loading && <StripSkeleton />
      )}
      {data.error && (
        <SectionError
          onRetry={() => void rpc('ui.search_retry', { scope: 'strips' }).catch(() => {})}
        />
      )}
    </div>
  );
});

const CatalogLyricsSection = memo(function CatalogLyricsSection() {
  const data = useSlice('ui.search_lyrics', (s) => s);
  if (!data) return null;

  return (
    <>
      {data.error && data.hits.length === 0 ? (
        <SectionError
          onRetry={() => void rpc('ui.search_retry', { scope: 'lyrics' }).catch(() => {})}
        />
      ) : (
        <LyricsRow hits={data.hits} hasMore={data.more} fetchingMore={data.fetching_more} />
      )}
      {data.more_error && (
        <SectionError
          onRetry={() => void rpc('ui.search_more', { scope: 'lyrics' }).catch(() => {})}
        />
      )}
    </>
  );
});

const CatalogTracksSection = memo(function CatalogTracksSection({
  empty,
  query,
  onMore,
}: {
  empty: boolean;
  query: string;
  onMore: () => void;
}) {
  const t = useT();
  const data = useSlice('ui.search_tracks', (s) => s);
  if (!data) return null;

  if (empty) {
    return (
      <div className="sr-state-wrap">
        <Empty
          icon={<DatabaseIcon size={24} />}
          title={t('searchCatalogEmptyTitle', { query })}
          hint={t('searchCatalogEmptyBody')}
          actionLabel={t('searchCatalogEmptyCta')}
          actionIcon={<CloudIcon size={14} />}
          onAction={() => void rpc('library.search_prefs', { mode: 'soundcloud' }).catch(() => {})}
        />
      </div>
    );
  }

  if (data.error && data.tracks.length === 0) {
    return (
      <SearchError
        trouble={data.error}
        onRetry={() => void rpc('ui.search_retry', { scope: 'tracks' }).catch(() => {})}
      />
    );
  }

  return (
    <>
      {data.layout === 'list' ? (
        <SearchTrackList
          tracks={data.tracks}
          selectionKey={data.selection_key}
          loading={data.loading}
          hasMore={data.more}
          fetchingMore={data.fetching_more}
          onMore={onMore}
        />
      ) : (
        <SearchWall
          items={data.tracks}
          selectionKey={data.selection_key}
          loading={data.loading}
          hasMore={data.more}
          fetchingMore={data.fetching_more}
          onMore={onMore}
        />
      )}
      {data.more_error && <SectionError onRetry={onMore} />}
    </>
  );
});

const CatalogCollectionsSection = memo(function CatalogCollectionsSection({
  kind,
}: {
  kind: 'albums' | 'playlists';
}) {
  const t = useT();
  const data = useSlice('ui.search_collections', (s) => s);
  const moreRef = useRef<HTMLDivElement | null>(null);
  const hasMore = kind === 'playlists' && Boolean(data?.playlists_more);
  const fetchingMore = kind === 'playlists' && Boolean(data?.playlists_fetching_more);
  const moreError = kind === 'playlists' && Boolean(data?.playlists_more_error);

  const onMore = useCallback(() => {
    void rpc('ui.search_more', { scope: 'playlists' }).catch(() => {});
  }, []);

  useEffect(() => {
    if (!hasMore || fetchingMore) return;
    const node = moreRef.current;
    if (!node || typeof IntersectionObserver === 'undefined') return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) onMore();
      },
      { rootMargin: '360px 0px' },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [hasMore, fetchingMore, onMore]);

  if (!data) return null;

  const items = kind === 'albums' ? data.albums : data.playlists;
  const loading = kind === 'albums' ? data.albums_loading : data.playlists_loading;
  const error = kind === 'albums' ? data.albums_error : data.playlists_error;

  if (error) {
    return (
      <SectionError onRetry={() => void rpc('ui.search_retry', { scope: kind }).catch(() => {})} />
    );
  }
  if (loading && items.length === 0) return <StripSkeleton />;
  if (items.length > 0) {
    return (
      <>
        <CollectionList items={items} query={data.query} />
        {hasMore && (
          <div ref={moreRef} className="sr-wall__more">
            {fetchingMore && <span className="sr-wall__spin" />}
          </div>
        )}
        {moreError && <SectionError onRetry={onMore} />}
      </>
    );
  }
  return (
    <div className="sr-state-wrap">
      <Empty
        icon={<DatabaseIcon size={24} />}
        title={t('searchCatalogEmptyTitle', { query: data.query })}
        hint={t('searchCatalogEmptyBody')}
      />
    </div>
  );
});

export const SearchResults = memo(function SearchResults() {
  const state = useSlice('ui.search_state', (s) => s);
  const onMoreTracks = useCallback(() => {
    void rpc('ui.search_more', { scope: 'tracks' }).catch(() => {});
  }, []);

  if (!state) return null;
  if (state.mode === 'vibe') {
    return <VibeResultsView query={state.query} empty={state.empty} onMoreTracks={onMoreTracks} />;
  }
  if (state.mode === 'soundcloud') {
    return (
      <SoundCloudResultsView query={state.query} empty={state.empty} onMoreTracks={onMoreTracks} />
    );
  }

  const tabs = <ResultKindTabs active={state.kind} />;

  if (state.kind === 'albums' || state.kind === 'playlists') {
    return (
      <div className="sr-body">
        {tabs}
        <ProfileScope id="search-collections">
          <CatalogCollectionsSection kind={state.kind} />
        </ProfileScope>
      </div>
    );
  }

  if (state.kind === 'artists') {
    return (
      <div className="sr-body">
        {tabs}
        <ProfileScope id="search-strips">
          <CatalogStripsSection artistsOnly />
        </ProfileScope>
      </div>
    );
  }

  return (
    <div className="sr-body">
      <ProfileScope id="search-strips">
        {tabs}
        <CatalogStripsSection artistsOnly={false} />
      </ProfileScope>
      <ProfileScope id="search-lyrics">
        <CatalogLyricsSection />
      </ProfileScope>
      <ProfileScope id="search-tracks">
        <CatalogTracksSection empty={state.empty} query={state.query} onMore={onMoreTracks} />
      </ProfileScope>
    </div>
  );
});
