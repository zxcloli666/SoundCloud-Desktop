import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { formatCount, HeartIcon, ListMusicIcon, UsersIcon } from '../ui';
import type { WaitScope } from './scope';

type Counts = { likes: number; playlists: number; followings: number };
const sameCounts = (a: Counts, b: Counts) =>
  a.likes === b.likes && a.playlists === b.playlists && a.followings === b.followings;

export const WaitChips = memo(function WaitChips({ scope }: { scope: WaitScope }) {
  const t = useT();
  const counts = useSlice(
    'auth.session',
    (s): Counts => {
      const u = s?.user;
      return {
        likes: u?.likes_count ?? u?.public_favorites_count ?? 0,
        playlists: u?.playlist_count ?? 0,
        followings: u?.followings_count ?? 0,
      };
    },
    sameCounts,
  );
  const current = scope === 'tracks' ? 'playlists' : scope;

  const items = [
    {
      id: 'likes' as const,
      icon: <HeartIcon size={12} />,
      label: t('libLikedTracks'),
      count: counts.likes,
    },
    {
      id: 'playlists' as const,
      icon: <ListMusicIcon size={12} />,
      label: t('libYourPlaylists'),
      count: counts.playlists,
    },
    {
      id: 'followings' as const,
      icon: <UsersIcon size={12} />,
      label: t('libArtists'),
      count: counts.followings,
    },
  ].filter((item) => item.count > 0);

  if (items.length === 0) return null;

  return (
    <div className="sw-chips">
      {items.map((item) => (
        <span
          key={item.id}
          title={item.label}
          className={item.id === current ? 'sw-chip is-lit' : 'sw-chip'}
        >
          {item.icon}
          <span>{formatCount(item.count)}</span>
        </span>
      ))}
    </div>
  );
});
