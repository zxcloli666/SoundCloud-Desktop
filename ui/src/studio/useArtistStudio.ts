import { useCallback, useSyncExternalStore } from 'react';
import { APP_LINKS, rpc, useSlice } from '../core';
import type { AuthSession } from '../core/gen/rpc';

export const STUDIO_DISMISS_KEYS = {
  home: 'scd.artistStudio.homeDismissed',
  profile: 'scd.artistStudio.profileDismissed',
} as const;

type DismissSlot = keyof typeof STUDIO_DISMISS_KEYS;

type ArtistSessionInfo = {
  isArtist: boolean;
  publicTracksCount: number;
};

type ExtendedUser = NonNullable<AuthSession['user']> & {
  is_artist?: boolean;
  public_tracks_count?: number;
};

export type ArtistStudioState = {
  isArtist: boolean;
  publicTracksCount: number;
  homeDismissed: boolean;
  profileDismissed: boolean;
  dismissHome: () => void;
  dismissProfile: () => void;
  openStudio: () => void;
};

const listeners = new Set<() => void>();

function readDismissed(slot: DismissSlot): boolean {
  try {
    return window.localStorage.getItem(STUDIO_DISMISS_KEYS[slot]) === '1';
  } catch {
    return false;
  }
}

let homeDismissedCache = readDismissed('home');
let profileDismissedCache = readDismissed('profile');

function subscribeDismiss(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function setDismissed(slot: DismissSlot) {
  if (slot === 'home') {
    if (homeDismissedCache) return;
    homeDismissedCache = true;
  } else {
    if (profileDismissedCache) return;
    profileDismissedCache = true;
  }
  try {
    window.localStorage.setItem(STUDIO_DISMISS_KEYS[slot], '1');
  } catch {}
  for (const listener of listeners) listener();
}

function getHomeDismissed(): boolean {
  return homeDismissedCache;
}

function getProfileDismissed(): boolean {
  return profileDismissedCache;
}

function selectArtistInfo(session: AuthSession | undefined): ArtistSessionInfo {
  const user = session?.user as ExtendedUser | null | undefined;
  return {
    isArtist: user?.is_artist === true,
    publicTracksCount: typeof user?.public_tracks_count === 'number' ? user.public_tracks_count : 0,
  };
}

function sameArtistInfo(a: ArtistSessionInfo, b: ArtistSessionInfo): boolean {
  return a.isArtist === b.isArtist && a.publicTracksCount === b.publicTracksCount;
}

export function getArtistStudioUrl(): string {
  const links = APP_LINKS as typeof APP_LINKS & { portalStudio?: string };
  return links.portalStudio ?? `${APP_LINKS.portal}/studio`;
}

export function openArtistStudio(): void {
  void rpc('opener.open_url', { url: getArtistStudioUrl() }).catch(() => {});
}

export function useArtistStudio(): ArtistStudioState {
  const { isArtist, publicTracksCount } = useSlice(
    'auth.session',
    selectArtistInfo,
    sameArtistInfo,
  );
  const homeDismissed = useSyncExternalStore(subscribeDismiss, getHomeDismissed, getHomeDismissed);
  const profileDismissed = useSyncExternalStore(
    subscribeDismiss,
    getProfileDismissed,
    getProfileDismissed,
  );

  const dismissHome = useCallback(() => setDismissed('home'), []);
  const dismissProfile = useCallback(() => setDismissed('profile'), []);
  const openStudio = useCallback(() => openArtistStudio(), []);

  return {
    isArtist,
    publicTracksCount,
    homeDismissed,
    profileDismissed,
    dismissHome,
    dismissProfile,
    openStudio,
  };
}
