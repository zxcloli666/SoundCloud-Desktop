import { memo, type ReactNode, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PinnedArtist, PinnedPlaylist } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { NavLink } from '../router';
import {
  ActivityIcon,
  Avatar,
  ChevronDownIcon,
  ClockIcon,
  CloseIcon,
  DislikeIcon,
  EllipsisIcon,
  HeartIcon,
  imageProxyUrl,
  MusicNoteIcon,
  StarIcon,
  UsersIcon,
} from '../ui';
import { DEFAULT_QUICK_IDS, resolveLayoutIds } from './SidebarChrome';

const QUICK_META: Record<string, { label: MessageKey; icon: ReactNode }> = {
  history: { label: 'quickHistory', icon: <ClockIcon size={16} /> },
  likes: { label: 'quickLikes', icon: <HeartIcon size={15} /> },
  superlikes: { label: 'quickSuperlikes', icon: <StarIcon size={15} filled={false} /> },
  playlists: { label: 'quickPlaylists', icon: <MusicNoteIcon size={16} /> },
  following: { label: 'quickFollowing', icon: <UsersIcon size={16} /> },
  stats: { label: 'quickStats', icon: <ActivityIcon size={15} /> },
  dislikes: { label: 'quickDislikes', icon: <DislikeIcon size={15} /> },
};

const DEFAULT_VISIBLE_QUICK = ['history'] as const;

type PinsView = {
  playlists: readonly PinnedPlaylist[];
  artists: readonly PinnedArtist[];
};

function samePins(a: PinsView, b: PinsView): boolean {
  if (a.playlists.length !== b.playlists.length || a.artists.length !== b.artists.length) {
    return false;
  }
  for (let i = 0; i < a.playlists.length; i += 1) {
    const ap = a.playlists[i];
    const bp = b.playlists[i];
    if (!ap || !bp || ap.urn !== bp.urn || ap.title !== bp.title) return false;
  }
  for (let i = 0; i < a.artists.length; i += 1) {
    const aa = a.artists[i];
    const ba = b.artists[i];
    if (!aa || !ba || aa.id !== ba.id || aa.name !== ba.name) return false;
  }
  return true;
}

function QuickRow({
  to,
  icon,
  title,
  collapsed,
  unpinLabel,
  onUnpin,
}: {
  to: string;
  icon: ReactNode;
  title: string;
  collapsed: boolean;
  unpinLabel?: string;
  onUnpin?: () => void;
}) {
  return (
    <div className="sh-pin-wrap">
      <NavLink to={to} exact title={collapsed ? title : undefined} className="sh-row sh-row--sub">
        <span className="sh-row__icon">{icon}</span>
        <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>{title}</span>
      </NavLink>
      {!collapsed && onUnpin && unpinLabel && (
        <button
          type="button"
          className="sh-pin-unpin"
          aria-label={unpinLabel}
          title={unpinLabel}
          onClick={onUnpin}
        >
          <CloseIcon size={10} />
        </button>
      )}
    </div>
  );
}

export const SidebarPins = memo(function SidebarPins({
  collapsed,
  hiddenNav,
}: {
  collapsed: boolean;
  hiddenNav: ReadonlyArray<{ id: string; to: string; label: MessageKey; icon: ReactNode }>;
}) {
  const t = useT();
  const [moreOpen, setMoreOpen] = useState(false);
  const quickLayout = useSlice('settings.desktop', (s) => s?.layouts.quick);
  const pins = useSlice(
    'settings.desktop',
    (s): PinsView => ({
      playlists: s?.pinnedPlaylists ?? [],
      artists: s?.pinnedArtists ?? [],
    }),
    samePins,
  );

  const { visible, hidden } = resolveLayoutIds(
    quickLayout,
    DEFAULT_QUICK_IDS,
    DEFAULT_VISIBLE_QUICK,
  );
  const hasMore = hiddenNav.length > 0 || hidden.length > 0;

  return (
    <>
      <div data-ui="sidebar-pins" className="sh-pins">
        {visible.map((id) => {
          const meta = QUICK_META[id];
          if (!meta) return null;
          return (
            <QuickRow
              key={id}
              to={`/library/${id}`}
              icon={meta.icon}
              title={t(meta.label)}
              collapsed={collapsed}
            />
          );
        })}

        {pins.playlists.map((pl) => {
          const cover = imageProxyUrl(pl.artworkUrl, 't200x200');
          return (
            <QuickRow
              key={pl.urn}
              to={`/playlist/${encodeURIComponent(pl.urn)}`}
              title={pl.title}
              collapsed={collapsed}
              unpinLabel={t('sidebarUnpin')}
              onUnpin={() =>
                void rpc('settings.desktop_unpin_playlist', { urn: pl.urn }).catch(() => {})
              }
              icon={
                cover ? (
                  <img
                    src={cover}
                    alt=""
                    className="sh-pin-cover"
                    decoding="async"
                    loading="lazy"
                  />
                ) : (
                  <MusicNoteIcon size={16} />
                )
              }
            />
          );
        })}

        {pins.playlists.length > 0 && pins.artists.length > 0 && <div className="sh-pins__sep" />}

        {pins.artists.map((artist) => (
          <QuickRow
            key={artist.id}
            to={artist.path || `/artist/${encodeURIComponent(artist.id)}`}
            title={artist.name}
            collapsed={collapsed}
            unpinLabel={t('sidebarUnpin')}
            onUnpin={() =>
              void rpc('settings.desktop_unpin_artist', { id: artist.id }).catch(() => {})
            }
            icon={<Avatar src={artist.avatarUrl} alt={artist.name} size={20} />}
          />
        ))}
      </div>

      {hasMore && (
        <div data-ui="sidebar-more" className={moreOpen ? 'sh-more is-open' : 'sh-more'}>
          <button
            type="button"
            className="sh-row sh-row--sub"
            aria-expanded={moreOpen}
            title={collapsed ? t('sidebarMore') : undefined}
            onClick={() => setMoreOpen((v) => !v)}
          >
            <span className="sh-row__icon">
              <EllipsisIcon size={16} />
            </span>
            <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
              {t('sidebarMore')}
            </span>
            {!collapsed && (
              <span className={moreOpen ? 'sh-more__chev is-open' : 'sh-more__chev'}>
                <ChevronDownIcon size={13} />
              </span>
            )}
          </button>
          {moreOpen && (
            <div className="sh-more__list">
              {hiddenNav.map((item) => (
                <QuickRow
                  key={`nav:${item.id}`}
                  to={item.to}
                  icon={item.icon}
                  title={t(item.label)}
                  collapsed={collapsed}
                />
              ))}
              {hidden.map((id) => {
                const meta = QUICK_META[id];
                if (!meta) return null;
                return (
                  <QuickRow
                    key={`q:${id}`}
                    to={`/library/${id}`}
                    icon={meta.icon}
                    title={t(meta.label)}
                    collapsed={collapsed}
                  />
                );
              })}
            </div>
          )}
        </div>
      )}
    </>
  );
});
