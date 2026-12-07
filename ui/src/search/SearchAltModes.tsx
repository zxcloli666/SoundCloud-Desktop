import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloudIcon, Empty, RefreshIcon, SparklesIcon } from '../ui';
import { EntityStrip } from './EntityStrip';
import { SearchError, SectionError, StripSkeleton } from './SearchState';
import { SearchTrackList } from './SearchTrackList';
import { SearchWall } from './SearchWall';

const SoundCloudStripsSection = memo(function SoundCloudStripsSection() {
  const t = useT();
  const data = useSlice('ui.search_strips', (s) => s);
  if (!data) return null;

  return (
    <div className="sr-chips-wrap">
      {data.loading && data.scUserChips.length === 0 && data.scPlaylistChips.length === 0 && (
        <StripSkeleton />
      )}
      {data.scUserChips.length > 0 && (
        <EntityStrip items={data.scUserChips} label={t('searchArtistsUsers')} query={data.query} />
      )}
      {data.scPlaylistChips.length > 0 && (
        <EntityStrip items={data.scPlaylistChips} label={t('searchPlaylists')} query={data.query} />
      )}
      {data.error && (
        <SectionError
          onRetry={() => void rpc('ui.search_retry', { scope: 'strips' }).catch(() => {})}
        />
      )}
    </div>
  );
});

const SoundCloudTracksSection = memo(function SoundCloudTracksSection({
  query,
  empty,
  onMoreTracks,
}: {
  query: string;
  empty: boolean;
  onMoreTracks: () => void;
}) {
  const t = useT();
  const data = useSlice('ui.search_tracks', (s) => s);
  if (!data) return null;

  if (empty) {
    return (
      <div className="sr-state-wrap">
        <Empty
          icon={<CloudIcon size={24} />}
          title={t('searchScEmptyTitle', { query })}
          hint={t('searchScEmptyBody')}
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
          selectionKey={data.selectionKey}
          loading={data.loading}
          hasMore={data.more}
          fetchingMore={data.fetchingMore}
          onMore={onMoreTracks}
        />
      ) : (
        <SearchWall
          items={data.tracks}
          selectionKey={data.selectionKey}
          loading={data.loading}
          hasMore={data.more}
          fetchingMore={data.fetchingMore}
          onMore={onMoreTracks}
        />
      )}
      {data.moreError && <SectionError onRetry={onMoreTracks} />}
    </>
  );
});

export const VibeResultsView = memo(function VibeResultsView({
  query,
  empty,
  onMoreTracks,
}: {
  query: string;
  empty: boolean;
  onMoreTracks: () => void;
}) {
  const t = useT();
  const data = useSlice('ui.search_tracks', (s) => s);
  if (!data) return null;

  if (data.vibeSlow) {
    return (
      <div className="sr-state-wrap">
        <Empty
          icon={<SparklesIcon size={24} />}
          title={t('searchVibeSlowTitle')}
          hint={t('searchVibeSlowBody')}
          actionLabel={t('retry')}
          actionIcon={<RefreshIcon size={14} />}
          onAction={() => void rpc('ui.search_retry', { scope: 'vibe' }).catch(() => {})}
        />
      </div>
    );
  }

  if (data.error && data.tracks.length === 0) {
    return (
      <SearchError
        trouble={data.error}
        onRetry={() => void rpc('ui.search_retry', { scope: 'vibe' }).catch(() => {})}
      />
    );
  }

  if (empty) {
    return (
      <div className="sr-state-wrap">
        <Empty
          icon={<SparklesIcon size={24} />}
          title={t('searchVibeEmptyTitle', { query })}
          hint={t('searchVibeEmptyBody')}
        />
      </div>
    );
  }

  return (
    <div className="sr-body">
      {data.vibePreparing && (
        <p className="sr-vibe-prep">
          <SparklesIcon size={14} />
          <span>{t('searchVibePreparingTitle')}</span>
        </p>
      )}
      <ProfileScope id="search-tracks">
        {data.layout === 'list' ? (
          <SearchTrackList
            tracks={data.tracks}
            selectionKey={data.selectionKey}
            loading={data.loading}
            hasMore={data.more}
            fetchingMore={data.fetchingMore}
            onMore={onMoreTracks}
          />
        ) : (
          <SearchWall
            items={data.tracks}
            selectionKey={data.selectionKey}
            vibe
            loading={data.loading}
            hasMore={data.more}
            fetchingMore={data.fetchingMore}
            onMore={onMoreTracks}
          />
        )}
      </ProfileScope>
    </div>
  );
});

export const SoundCloudResultsView = memo(function SoundCloudResultsView({
  query,
  empty,
  onMoreTracks,
}: {
  query: string;
  empty: boolean;
  onMoreTracks: () => void;
}) {
  return (
    <div className="sr-body">
      <ProfileScope id="search-strips">
        <SoundCloudStripsSection />
      </ProfileScope>
      <ProfileScope id="search-tracks">
        <SoundCloudTracksSection query={query} empty={empty} onMoreTracks={onMoreTracks} />
      </ProfileScope>
    </div>
  );
});
