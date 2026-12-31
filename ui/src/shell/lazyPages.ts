import { type ComponentType, lazy } from 'react';
import { matchRoute } from '../router';

const cache = new Map<string, unknown>();

function makeLazy<P extends object>(
  key: string,
  load: () => Promise<{ default: ComponentType<P> }>,
) {
  let pending: Promise<{ default: ComponentType<P> }> | null = null;
  const run = () => {
    if (!pending) {
      pending = load().then((mod) => {
        cache.set(key, mod.default);
        return mod;
      });
    }
    return pending;
  };
  return {
    load: run,
    Component: lazy(run),
    sync: () => cache.get(key) as ComponentType<P> | undefined,
  };
}

export const homePage = makeLazy<Record<string, never>>('home', () =>
  import('../home').then((m) => ({ default: m.HomePage })),
);
export const discoverPage = makeLazy<Record<string, never>>('discover', () =>
  import('../discover').then((m) => ({ default: m.DiscoverPage })),
);
export const momentsPage = makeLazy<Record<string, never>>('moments', () =>
  import('../moments').then((m) => ({ default: m.MomentsPage })),
);
export const recapPage = makeLazy<Record<string, never>>('recap', () =>
  import('../recap').then((m) => ({ default: m.RecapPage })),
);
export const searchPage = makeLazy<Record<string, never>>('search', () =>
  import('../search').then((m) => ({ default: m.SearchPage })),
);
export const libraryPage = makeLazy<Record<string, never>>('library', () =>
  import('../library/LibraryPage').then((m) => ({ default: m.LibraryPage })),
);
export const libraryReleasesPage = makeLazy<Record<string, never>>('libraryReleases', () =>
  import('../library/ReleasesPage').then((m) => ({ default: m.ReleasesPage })),
);
export const libraryCollectionPage = makeLazy<{ section: string }>('librarySection', () =>
  import('../library/LibraryCollectionPage').then((m) => ({ default: m.LibraryCollectionPage })),
);
export const offlinePage = makeLazy<{
  initialSection?: 'likes' | 'playlists' | 'cached' | 'local';
  initialScope?: string;
}>('offline', () => import('../offline/OfflinePage').then((m) => ({ default: m.OfflinePage })));
export const playlistPage = makeLazy<{ urn: string }>('playlist', () =>
  import('../playlist').then((m) => ({ default: m.PlaylistPage })),
);
export const albumPage = makeLazy<{ id: string }>('album', () =>
  import('../album').then((m) => ({ default: m.AlbumPage })),
);
export const trackPage = makeLazy<{ urn: string }>('track', () =>
  import('../track').then((m) => ({ default: m.TrackPage })),
);
export const settingsPage = makeLazy<Record<string, never>>('settings', () =>
  import('../settings/SettingsPage').then((m) => ({ default: m.SettingsPage })),
);
export const starPage = makeLazy<Record<string, never>>('star', () =>
  import('../star/StarPage').then((m) => ({ default: m.StarPage })),
);
export const artistPage = makeLazy<{ id: string }>('artist', () =>
  import('../people/ArtistPage').then((m) => ({ default: m.ArtistPage })),
);
export const userPage = makeLazy<{ urn: string }>('user', () =>
  import('../people/UserPage').then((m) => ({ default: m.UserPage })),
);
export const chatsPage = makeLazy<{ selectedId?: string }>('chats', () =>
  import('../chat/ChatsPage').then((m) => ({ default: m.ChatsPage })),
);
export const chatStoragePage = makeLazy<Record<string, never>>('chatStorage', () =>
  import('../chat/storage/ChatStoragePage').then((m) => ({ default: m.ChatStoragePage })),
);
export const loginPage = makeLazy<Record<string, never>>('login', () =>
  import('../auth/LoginPage').then((m) => ({ default: m.LoginPage })),
);

export function preloadLogin(): Promise<unknown> {
  return loginPage.load();
}

export function preloadRoute(pathname: string): Promise<unknown> {
  const route = matchRoute(pathname);
  switch (route.kind) {
    case 'home':
      return homePage.load();
    case 'discover':
      return discoverPage.load();
    case 'moments':
      return momentsPage.load();
    case 'recap':
      return recapPage.load();
    case 'search':
      return searchPage.load();
    case 'library':
      return libraryPage.load();
    case 'libraryReleases':
      return libraryReleasesPage.load();
    case 'librarySection':
      return libraryCollectionPage.load();
    case 'offline':
      return offlinePage.load();
    case 'playlist':
      return playlistPage.load();
    case 'album':
      return albumPage.load();
    case 'track':
      return trackPage.load();
    case 'settings':
      return settingsPage.load();
    case 'star':
      return starPage.load();
    case 'artist':
      return artistPage.load();
    case 'user':
      return userPage.load();
    case 'chats':
      return chatsPage.load();
    case 'chatStorage':
      return chatStoragePage.load();
    default:
      return Promise.resolve();
  }
}
