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

export const BLOCK_LABELS: Record<LibraryHubBlock, MessageKey> = {
  fresh: 'libFreshTitle',
  continue: 'libContinue',
  stats: 'libStatsTitle',
  playlists: 'libYourPlaylists',
  likedPlaylists: 'libLikedPlaylists',
  likedAlbums: 'libLikedAlbums',
  local: 'libLocalFiles',
  artists: 'libArtists',
  superlikes: 'quickSuperlikes',
  likes: 'libLikedTracks',
  dislikes: 'libDislikesTitle',
};

const WAIT_SCOPES: Partial<Record<LibraryHubBlock, WaitScope>> = {
  playlists: 'playlists',
  likedPlaylists: 'playlists',
  likedAlbums: 'playlists',
  artists: 'followings',
  likes: 'likes',
};

const WAIT_ICONS: Partial<Record<LibraryHubBlock, ReactNode>> = {
  playlists: <ListMusicIcon size={16} />,
  likedPlaylists: <BookmarkIcon size={16} />,
  likedAlbums: <DiscIcon size={16} />,
  artists: <UsersIcon size={16} />,
  likes: <HeartIcon size={16} />,
};

export const LibraryHubBody = memo(function LibraryHubBody() {
  const t = useT();
  const blocks = useSlice('ui.library_layout', (l) => l?.blocks ?? EMPTY_BLOCKS);
  const hub = useSlice('ui.library_hub', (h) => h);
  const retryAll = useCallback(() => {
    void rpc('ui.library_refresh', { scope: 'hub' }).catch(() => {});
  }, []);

  if (!hub) return null;

  const waitMap = new Map(
    hub.waitingRails.map((w, i) => [w.id, { notice: w.notice, lead: i === 0 }]),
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
        if (hub.continueTracks.length === 0) return null;
        return (
          <ProfileScope id="library-continue">
            <CollectionRail
              icon={<ClockIcon size={16} />}
              title={t('libContinue')}
              to="/library/history"
            >
              {hub.continueTracks.map((tr) => (
                <LibraryTrackCard key={tr.key} item={tr} source="continue" />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'stats':
        if (hub.recapYear) return <RecapTeaserCard year={hub.recapYear} />;
        if (!hub.statsTeaser) return null;
        return (
          <ProfileScope id="library-stats">
            <StatsTeaserCard stats={hub.statsTeaser} />
          </ProfileScope>
        );
      case 'playlists':
        if (hub.playlists.length === 0) return null;
        return (
          <ProfileScope id="library-playlists">
            <CollectionRail
              icon={<ListMusicIcon size={16} />}
              title={t('libYourPlaylists')}
              count={hub.playlistsCount}
              to="/library/playlists"
            >
              {hub.playlists.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'likedPlaylists':
        if (hub.likedPlaylists.length === 0) return null;
        return (
          <ProfileScope id="library-liked-playlists">
            <CollectionRail
              icon={<BookmarkIcon size={16} />}
              title={t('libLikedPlaylists')}
              to="/library/playlists"
            >
              {hub.likedPlaylists.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'likedAlbums':
        if (hub.likedAlbums.length === 0) return null;
        return (
          <ProfileScope id="library-liked-albums">
            <CollectionRail
              icon={<DiscIcon size={16} />}
              title={t('libLikedAlbums')}
              to="/library/playlists"
            >
              {hub.likedAlbums.map((pl) => (
                <LibraryPlaylistCard key={pl.urn} item={pl} rail />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'local':
        if (hub.localTracks.length === 0) return null;
        return (
          <ProfileScope id="library-local">
            <CollectionRail
              icon={<HardDriveIcon size={16} />}
              title={t('libLocalFiles')}
              count={hub.localCount}
              to="/offline/local"
            >
              {hub.localTracks.map((tr) => (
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
              count={hub.artistsCount}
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
              count={hub.superlikesCount}
              to="/library/superlikes"
            >
              {hub.superlikes.map((tr) => (
                <LibraryTrackCard key={tr.urn} item={tr} source="hubSuperlikes" fixedSuperliked />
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
              count={hub.likesCount}
              to="/library/likes"
            >
              {hub.likes.map((tr) => (
                <LibraryTrackCard
                  key={tr.urn}
                  item={tr}
                  source="hubLikes"
                  fixedLiked
                  fixedSuperliked={tr.superliked}
                />
              ))}
            </CollectionRail>
          </ProfileScope>
        );
      case 'dislikes':
        if (hub.genre) return null;
        return <DislikesBanner count={hub.dislikedCount} />;
    }
  };

  return (
    <>
      {hub.libraryEmpty && (
        <div className="lib-empty-wrap">
          {hub.notice ? (
            <SyncNoticeCard notice={hub.notice} ownedByMe scope="likes" onRetry={retryAll} />
          ) : (
            <p className="lib-empty-msg">{t('libEmptyAll')}</p>
          )}
        </div>
      )}
      {blocks.map((id) => {
        const node = renderBlock(id);
        return node ? <div key={id}>{node}</div> : null;
      })}
    </>
  );
});
