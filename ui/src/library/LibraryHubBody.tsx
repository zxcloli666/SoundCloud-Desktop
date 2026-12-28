import { memo, type ReactNode, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { LibraryHubBlock } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import type { WaitScope } from '../sync-wait';
import {
  BookmarkIcon,
  ClockIcon,
  DiscIcon,
  HardDriveIcon,
  HeartIcon,
  ListMusicIcon,
  StarIcon,
  UsersIcon,
} from '../ui';
import { CollectionRail } from './CollectionRail';
import { FreshDrops } from './FreshDrops';
import {
  LibraryArtistCard,
  LibraryLocalCard,
  LibraryPlaylistCard,
  LibraryTrackCard,
} from './LibraryCards';
import { SyncNoticeCard, WaitStripCard } from './LibraryNotices';
import { DislikesBanner, RecapTeaserCard, StatsTeaserCard } from './LibraryTeasers';

const EMPTY_BLOCKS: LibraryHubBlock[] = [];

const BLOCK_LABELS: Record<LibraryHubBlock, MessageKey> = {
  fresh: 'libFreshTitle',
  continue: 'libContinue',
  stats: 'libStatsTitle',
  playlists: 'libYourPlaylists',
  liked_playlists: 'libLikedPlaylists',
  liked_albums: 'libLikedAlbums',
  local: 'libLocalFiles',
  artists: 'libArtists',
  superlikes: 'quickSuperlikes',
  likes: 'libLikedTracks',
  dislikes: 'libDislikesTitle',
};

const WAIT_SCOPES: Partial<Record<LibraryHubBlock, WaitScope>> = {
  playlists: 'playlists',
  liked_playlists: 'playlists',
  liked_albums: 'playlists',
  artists: 'followings',
  likes: 'likes',
};

const WAIT_ICONS: Partial<Record<LibraryHubBlock, ReactNode>> = {
  playlists: <ListMusicIcon size={16} />,
  liked_playlists: <BookmarkIcon size={16} />,
  liked_albums: <DiscIcon size={16} />,
  artists: <UsersIcon size={16} />,
  likes: <HeartIcon size={16} />,
};

export const LibraryHubBody = memo(function LibraryHubBody({
  only,
  hideEmpty = false,
}: {
  only?: readonly LibraryHubBlock[];
  hideEmpty?: boolean;
} = {}) {
  const t = useT();
  const blocks = useSlice('ui.library_layout', (l) => l?.blocks ?? EMPTY_BLOCKS);
  const hub = useSlice('ui.library_hub', (h) => h);
  const retryAll = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'hub' }).catch(() => {});
  }, []);

  if (!hub) return null;

  const visible = only ? blocks.filter((id) => only.includes(id)) : blocks;

  const waitMap = new Map(
    hub.waiting_rails.map((w, i) => [w.id, { notice: w.notice, lead: i === 0 }]),
  );

  const renderBlock = (id: LibraryHubBlock): ReactNode => {
    const waiting = waitMap.get(id);
    if (waiting) {
      return (
        <WaitStripCard
          icon={WAIT_ICONS[id] ?? <HeartIcon size={16} />}
          title={t(BLOCK_LABELS[id])}
          notice={waiting.notice}
          scope={WAIT_SCOPES[id] ?? 'tracks'}
          lead={waiting.lead}
        />
      );
    }
    switch (id) {
      case 'fresh':
        return (
          <ProfileScope id="library-fresh">
            <FreshDrops />
          </ProfileScope>
        );
      case 'continue':
        if (hub.continue_tracks.length === 0) return null;
        return (
          <ProfileScope id="library-continue">
            <CollectionRail
              icon={<ClockIcon size={16} />}
              title={t('libContinue')}
              to="/library/history"
            >
              {hub.continue_tracks.map((tr) => (
                <LibraryTrackCard key={tr.key} item={tr} source="continue" />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'stats':
        if (hub.recap_year) return <RecapTeaserCard year={hub.recap_year} />;
        if (!hub.stats_teaser) return null;
        return (
          <ProfileScope id="library-stats">
            <StatsTeaserCard stats={hub.stats_teaser} />
          </ProfileScope>
        );
      case 'playlists':
        if (hub.playlists.length === 0) return null;
        return (
          <ProfileScope id="library-playlists">
            <CollectionRail
              icon={<ListMusicIcon size={16} />}
              title={t('libYourPlaylists')}
              count={hub.playlists_count}
              to="/library/playlists"
            >
              {hub.playlists.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'liked_playlists':
        if (hub.liked_playlists.length === 0) return null;
        return (
          <ProfileScope id="library-liked-playlists">
            <CollectionRail
              icon={<BookmarkIcon size={16} />}
              title={t('libLikedPlaylists')}
              to="/library/playlists"
            >
              {hub.liked_playlists.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'liked_albums':
        if (hub.liked_albums.length === 0) return null;
        return (
          <ProfileScope id="library-liked-albums">
            <CollectionRail
              icon={<DiscIcon size={16} />}
              title={t('libLikedAlbums')}
              to="/library/playlists"
            >
              {hub.liked_albums.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'local':
        if (hub.local_tracks.length === 0) return null;
        return (
          <ProfileScope id="library-local">
            <CollectionRail
              icon={<HardDriveIcon size={16} />}
              title={t('libLocalFiles')}
              count={hub.local_count}
              to="/offline/local"
            >
              {hub.local_tracks.map((tr) => (
                <LibraryLocalCard key={tr.urn} item={tr} />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'artists':
        if (hub.artists.length === 0) return null;
        return (
          <ProfileScope id="library-artists">
            <CollectionRail
              icon={<UsersIcon size={16} />}
              title={t('libArtists')}
              count={hub.artists_count}
              to="/library/following"
            >
              {hub.artists.map((u) => (
                <LibraryArtistCard key={u.urn} item={u} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'superlikes':
        if (hub.superlikes.length === 0) return null;
        return (
          <ProfileScope id="library-superlikes">
            <CollectionRail
              icon={<StarIcon size={16} filled />}
              title={t('quickSuperlikes')}
              count={hub.superlikes_count}
              to="/library/superlikes"
            >
              {hub.superlikes.map((tr) => (
                <LibraryTrackCard key={tr.urn} item={tr} source="hub_superlikes" fixedSuperliked />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'likes':
        if (hub.likes.length === 0) return null;
        return (
          <ProfileScope id="library-likes">
            <CollectionRail
              icon={<HeartIcon size={16} />}
              title={t('libLikedTracks')}
              count={hub.likes_count}
              to="/library/likes"
            >
              {hub.likes.map((tr) => (
                <LibraryTrackCard
                  key={tr.urn}
                  item={tr}
                  source="hub_likes"
                  fixedLiked
                  fixedSuperliked={tr.superliked}
                />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'dislikes':
        if (hub.genre) return null;
        return <DislikesBanner count={hub.disliked_count} />;
    }
  };

  return (
    <>
      {!hideEmpty && hub.library_empty && (
        <div className="lib-empty-wrap">
          {hub.notice ? (
            <SyncNoticeCard notice={hub.notice} ownedByMe scope="likes" onRetry={retryAll} />
          ) : (
            <p className="lib-empty-msg">{t('libEmptyAll')}</p>
          )}
        </div>
      )}
      {visible.map((id) => {
        const node = renderBlock(id);
        return node ? <div key={id}>{node}</div> : null;
      })}
    </>
  );
});
