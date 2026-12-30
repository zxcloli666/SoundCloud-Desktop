import type { MouseEvent } from 'react';
import { rpc } from '../core';
import type { LibraryOrderSection, TrackMenuSurface } from '../core/gen/rpc';

export type TrackMenuOpenOptions = {
  urn: string;
  surface: TrackMenuSurface;
  queueIndex?: number;
  selectionKey?: string | null;
  playlistUrn?: string | null;
  orderSection?: LibraryOrderSection;
  above?: boolean;
};

function menuPoint(event: MouseEvent): { x: number; y: number } {
  if (event.clientX !== 0 || event.clientY !== 0) {
    return { x: event.clientX, y: event.clientY };
  }
  const rect = event.currentTarget.getBoundingClientRect();
  return { x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 };
}

export function openTrackMenu(event: MouseEvent, opts: TrackMenuOpenOptions) {
  event.preventDefault();
  event.stopPropagation();
  const { x, y } = menuPoint(event);
  void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
  void rpc('ui.menu_open_track', {
    urn: opts.urn,
    surface: opts.surface,
    x,
    y,
    queue_index: opts.queueIndex ?? null,
    selection_key: opts.selectionKey ?? null,
    playlist_urn: opts.playlistUrn ?? null,
    order_section: opts.orderSection ?? null,
    above: opts.above ?? null,
  }).catch(() => {});
}

export function openPlaylistMenu(event: MouseEvent, urn: string, above = false) {
  event.preventDefault();
  event.stopPropagation();
  const { x, y } = menuPoint(event);
  void rpc('ui.menu_open_playlist', {
    urn,
    x,
    y,
    above: above || null,
  }).catch(() => {});
}

export function openAlbumMenu(
  event: MouseEvent,
  opts: {
    id: string;
    title?: string;
    artist?: string;
    coverRaw?: string | null;
    scPlaylistUrn?: string | null;
    above?: boolean;
  },
) {
  event.preventDefault();
  event.stopPropagation();
  const { x, y } = menuPoint(event);
  void rpc('ui.menu_open_album', {
    id: opts.id,
    x,
    y,
    above: opts.above,
    title: opts.title,
    artist: opts.artist,
    cover_raw: opts.coverRaw ?? undefined,
    sc_playlist_urn: opts.scPlaylistUrn ?? undefined,
  }).catch(() => {});
}

export function openArtistMenu(
  event: MouseEvent,
  opts: {
    id: string;
    kind: 'artist' | 'user';
    name?: string;
    avatarRaw?: string | null;
    above?: boolean;
  },
) {
  event.preventDefault();
  event.stopPropagation();
  const { x, y } = menuPoint(event);
  void rpc('ui.menu_open_artist', {
    id: opts.id,
    kind: opts.kind,
    x,
    y,
    above: opts.above,
    name: opts.name,
    avatar_raw: opts.avatarRaw ?? undefined,
  }).catch(() => {});
}
