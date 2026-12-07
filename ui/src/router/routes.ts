import type { NewsNavigate, StartupPage } from '../core/gen/rpc';

export type PageName =
  | 'home'
  | 'moments'
  | 'search'
  | 'library'
  | 'history'
  | 'offline'
  | 'track'
  | 'playlist'
  | 'user'
  | 'artist'
  | 'album'
  | 'discover'
  | 'star'
  | 'recap'
  | 'settings'
  | 'chats'
  | 'login';

export type RouteMatch =
  | { kind: 'index' }
  | { kind: 'home'; page: 'home' }
  | { kind: 'moments'; page: 'moments' }
  | { kind: 'search'; page: 'search' }
  | { kind: 'library'; page: 'library' }
  | { kind: 'librarySection'; page: 'library' | 'history'; section: string }
  | {
      kind: 'offline';
      page: 'offline';
      section?: 'likes' | 'playlists' | 'cached' | 'local';
      collection?: string;
    }
  | { kind: 'track'; page: 'track'; urn: string }
  | { kind: 'playlist'; page: 'playlist'; urn: string }
  | { kind: 'user'; page: 'user'; urn: string }
  | { kind: 'artist'; page: 'artist'; id: string }
  | { kind: 'album'; page: 'album'; id: string }
  | { kind: 'discover'; page: 'discover' }
  | { kind: 'star'; page: 'star' }
  | { kind: 'recap'; page: 'recap' }
  | { kind: 'settings'; page: 'settings' }
  | { kind: 'chats'; page: 'chats'; id?: string }
  | { kind: 'chatStorage'; page: 'chats' };

function decode(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

export function normalizePathname(raw: string): string {
  const path = (raw.split('?')[0] ?? '/').split('#')[0] ?? '/';
  if (path === '/' || path === '/index.html') return '/';
  return path.replace(/\/+$/, '') || '/';
}

export function startupPath(page: StartupPage | undefined): string {
  switch (page) {
    case 'search':
      return '/search';
    case 'library':
      return '/library';
    case 'settings':
      return '/settings';
    default:
      return '/home';
  }
}

export function matchRoute(rawPathname: string): RouteMatch {
  const pathname = normalizePathname(rawPathname);
  if (pathname === '/') return { kind: 'index' };
  const parts = pathname.slice(1).split('/');
  const head = parts[0];
  const second = parts[1];

  switch (head) {
    case 'home':
      return { kind: 'home', page: 'home' };
    case 'moments':
      return { kind: 'moments', page: 'moments' };
    case 'search':
      return { kind: 'search', page: 'search' };
    case 'library':
      if (second) {
        const section = decode(second);
        return {
          kind: 'librarySection',
          page: section === 'history' ? 'history' : 'library',
          section,
        };
      }
      return { kind: 'library', page: 'library' };
    case 'offline': {
      const third = parts[2];
      if (second === 'collection' && third) {
        return { kind: 'offline', page: 'offline', collection: decode(third) };
      }
      if (
        second === 'likes' ||
        second === 'playlists' ||
        second === 'cached' ||
        second === 'local'
      ) {
        return { kind: 'offline', page: 'offline', section: second };
      }
      return { kind: 'offline', page: 'offline' };
    }
    case 'track':
      if (second) return { kind: 'track', page: 'track', urn: decode(second) };
      return { kind: 'home', page: 'home' };
    case 'playlist':
      if (second) return { kind: 'playlist', page: 'playlist', urn: decode(second) };
      return { kind: 'library', page: 'library' };
    case 'user':
      if (second) return { kind: 'user', page: 'user', urn: decode(second) };
      return { kind: 'home', page: 'home' };
    case 'artist':
      if (second) return { kind: 'artist', page: 'artist', id: decode(second) };
      return { kind: 'discover', page: 'discover' };
    case 'album':
      if (second) return { kind: 'album', page: 'album', id: decode(second) };
      return { kind: 'discover', page: 'discover' };
    case 'discover':
      return { kind: 'discover', page: 'discover' };
    case 'star':
      return { kind: 'star', page: 'star' };
    case 'recap':
      return { kind: 'recap', page: 'recap' };
    case 'settings':
      return { kind: 'settings', page: 'settings' };
    case 'chats':
      if (second === 'storage') return { kind: 'chatStorage', page: 'chats' };
      if (second) return { kind: 'chats', page: 'chats', id: decode(second) };
      return { kind: 'chats', page: 'chats' };
    default:
      return { kind: 'index' };
  }
}

export function routeFromTray(route: string): string {
  const clean = route.trim().replace(/^\/+/, '');
  switch (clean) {
    case '':
    case 'home':
      return '/home';
    case 'settings':
      return '/settings';
    case 'offline':
    case 'downloads':
      return '/offline';
    case 'star':
      return '/star';
    case 'library':
      return '/library';
    case 'chats':
    case 'rooms':
      return '/chats';
    default:
      return `/${clean}`;
  }
}

export function routeFromNews(nav: NewsNavigate): string {
  switch (nav.kind) {
    case 'star':
      return '/star';
    case 'setting':
    case 'theme':
      return '/settings';
    case 'chat':
      return `/chats/${encodeURIComponent(nav.convId)}`;
    case 'newsChat':
      return '/chats/news';
    case 'room':
    case 'roomsOpen':
      return '/chats';
    case 'page':
      if (nav.page === 'librarySection' && nav.id) {
        return `/library/${encodeURIComponent(nav.id)}`;
      }
      if (
        (nav.page === 'track' ||
          nav.page === 'playlist' ||
          nav.page === 'user' ||
          nav.page === 'artist' ||
          nav.page === 'album') &&
        nav.id
      ) {
        return `/${nav.page}/${encodeURIComponent(nav.id)}`;
      }
      return `/${nav.page}`;
  }
}
