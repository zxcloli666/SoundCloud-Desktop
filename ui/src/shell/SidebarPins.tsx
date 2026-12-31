import { memo, type ReactNode, type PointerEvent as ReactPointerEvent, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PinnedArtist, PinnedPlaylist } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { isRouteActive, NavLink, usePathname, useSearch } from '../router';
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
  SafeImg,
  StarIcon,
  UsersIcon,
} from '../ui';
import { EMPTY_LAYOUT_ITEMS, sameLayoutItems } from './SidebarChrome';
import { FolderAssignMenu, SidebarFolders } from './SidebarFolders';
import { useSidebarReorder } from './useSidebarReorder';

const QUICK_META: Record<string, { label: MessageKey; icon: ReactNode }> = {
  history: { label: 'quickHistory', icon: <ClockIcon size={16} /> },
  likes: { label: 'quickLikes', icon: <HeartIcon size={15} /> },
  superlikes: { label: 'quickSuperlikes', icon: <StarIcon size={15} filled={false} /> },
  playlists: { label: 'quickPlaylists', icon: <MusicNoteIcon size={16} /> },
  following: { label: 'quickFollowing', icon: <UsersIcon size={16} /> },
  stats: { label: 'quickStats', icon: <ActivityIcon size={15} /> },
  dislikes: { label: 'quickDislikes', icon: <DislikeIcon size={15} /> },
};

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

function moveId(list: readonly string[], from: string, to: string): string[] {
  const fromIdx = list.indexOf(from);
  const toIdx = list.indexOf(to);
  if (fromIdx < 0 || toIdx < 0 || fromIdx === toIdx) return [...list];
  const next = [...list];
  const [item] = next.splice(fromIdx, 1);
  if (item !== undefined) next.splice(toIdx, 0, item);
  return next;
}

function QuickRow({
  to,
  icon,
  title,
  collapsed,
  unpinLabel,
  onUnpin,
  extraAction,
  exact = true,
  dragId,
  dragGroup,
  dragging,
  dragOver,
  onDragPointerDown,
}: {
  to: string;
  icon: ReactNode;
  title: string;
  collapsed: boolean;
  unpinLabel?: string;
  onUnpin?: () => void;
  extraAction?: ReactNode;
  exact?: boolean;
  dragId?: string;
  dragGroup?: string;
  dragging?: boolean;
  dragOver?: boolean;
  onDragPointerDown?: (event: ReactPointerEvent<HTMLElement>) => void;
}) {
  return (
    <div
      className="sh-pin-wrap"
      data-sidebar-drag-group={dragGroup}
      data-sidebar-drag-id={dragId}
      data-dragging={dragging ? 'true' : undefined}
      data-drag-over={dragOver ? 'true' : undefined}
      onPointerDown={onDragPointerDown}
    >
      <NavLink
        to={to}
        exact={exact}
        title={collapsed ? title : undefined}
        className="sh-row sh-row--sub"
      >
        <span className="sh-row__icon">{icon}</span>
        <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>{title}</span>
      </NavLink>
      {!collapsed && extraAction}
      {!collapsed && onUnpin && unpinLabel && (
        <button
          type="button"
          data-no-drag=""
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
  const pathname = usePathname();
  const search = useSearch();
  const [moreOpen, setMoreOpen] = useState(false);
  const drag = useSidebarReorder();
  const quickItems = useSlice('ui.layouts', (l) => l?.quick ?? EMPTY_LAYOUT_ITEMS, sameLayoutItems);
  const folders = useSlice('settings.desktop', (s) => s?.playlist_folders ?? []);
  const pins = useSlice(
    'ui.layouts',
    (l): PinsView => ({
      playlists: l?.pinned_playlists ?? [],
      artists: l?.pinned_artists ?? [],
    }),
    samePins,
  );

  const visible = quickItems.filter((e) => !e.hidden && e.id !== 'rest').map((e) => e.id);
  const hidden = quickItems.filter((e) => e.hidden && e.id !== 'rest').map((e) => e.id);
  const restVisible = quickItems.find((e) => e.id === 'rest')?.hidden !== true;
  const hasMore = restVisible && (hiddenNav.length > 0 || hidden.length > 0);
  const moreActive =
    hidden.some(
      (id) => QUICK_META[id] && isRouteActive(pathname, search, `/library/${id}`, true),
    ) || hiddenNav.some((item) => isRouteActive(pathname, search, item.to));
  const playlistUrns = pins.playlists.map((p) => p.urn);
  const artistIds = pins.artists.map((a) => a.id);

  const moveQuick = (from: string, to: string) =>
    void rpc('ui.appearance_layout_move', { scope: 'quick', from, to }).catch(() => {});
  const movePlaylist = (from: string, to: string) =>
    void rpc('settings.desktop_reorder_pinned_playlists', {
      urns: moveId(playlistUrns, from, to),
    }).catch(() => {});
  const moveArtist = (from: string, to: string) =>
    void rpc('settings.desktop_reorder_pinned_artists', {
      ids: moveId(artistIds, from, to),
    }).catch(() => {});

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
              dragId={id}
              dragGroup="quick"
              dragging={drag.draggingKey === `quick:${id}`}
              dragOver={drag.overKey === `quick:${id}`}
              onDragPointerDown={(e) => drag.beginDrag('quick', id, moveQuick, e)}
            />
          );
        })}

        <SidebarFolders collapsed={collapsed} playlists={pins.playlists} />

        {pins.playlists
          .filter((pl) => !folders.some((f) => f.playlist_urns.includes(pl.urn)))
          .map((pl) => {
            const cover = imageProxyUrl(pl.artwork_url, 't200x200');
            return (
              <QuickRow
                key={pl.urn}
                to={`/playlist/${encodeURIComponent(pl.urn)}`}
                title={pl.title}
                collapsed={collapsed}
                unpinLabel={t('sidebarUnpin')}
                extraAction={<FolderAssignMenu urn={pl.urn} folders={folders} />}
                dragId={pl.urn}
                dragGroup="pl"
                dragging={drag.draggingKey === `pl:${pl.urn}`}
                dragOver={drag.overKey === `pl:${pl.urn}`}
                onDragPointerDown={(e) => drag.beginDrag('pl', pl.urn, movePlaylist, e)}
                onUnpin={() =>
                  void rpc('settings.desktop_unpin_playlist', { urn: pl.urn }).catch(() => {})
                }
                icon={
                  <SafeImg
                    src={cover}
                    alt=""
                    className="sh-pin-cover"
                    decoding="async"
                    loading="lazy"
                    fallback={<MusicNoteIcon size={16} />}
                  />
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
            dragId={artist.id}
            dragGroup="artist"
            dragging={drag.draggingKey === `artist:${artist.id}`}
            dragOver={drag.overKey === `artist:${artist.id}`}
            onDragPointerDown={(e) => drag.beginDrag('artist', artist.id, moveArtist, e)}
            onUnpin={() =>
              void rpc('settings.desktop_unpin_artist', { id: artist.id }).catch(() => {})
            }
            icon={<Avatar src={artist.avatar_url} alt={artist.name} size={20} />}
          />
        ))}
      </div>

      {hasMore && (
        <div data-ui="sidebar-more" className={moreOpen ? 'sh-more is-open' : 'sh-more'}>
          <button
            type="button"
            className="sh-row sh-row--sub"
            data-active={moreActive ? 'true' : undefined}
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
                  exact={false}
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
