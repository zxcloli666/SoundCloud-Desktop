import { useSyncExternalStore } from 'react';
import { matchRoute, normalizePathname, type RouteMatch } from './routes';

type NavState = {
  pathname: string;
  search: string;
  index: number;
  length: number;
};

const listeners = new Set<() => void>();

function readIndex(): number {
  const idx = (window.history.state as { __scdIdx?: number } | null)?.__scdIdx;
  return typeof idx === 'number' && Number.isFinite(idx) ? idx : 0;
}

let state: NavState = {
  pathname: normalizePathname(window.location.pathname),
  search: window.location.search,
  index: readIndex(),
  length: readIndex() + 1,
};

function notify() {
  for (const listener of listeners) listener();
}

function syncFromLocation() {
  const pathname = normalizePathname(window.location.pathname);
  const search = window.location.search;
  const index = readIndex();
  const length = Math.max(state.length, index + 1);
  if (
    pathname === state.pathname &&
    search === state.search &&
    index === state.index &&
    length === state.length
  ) {
    return;
  }
  state = { pathname, search, index, length };
  notify();
}

window.addEventListener('popstate', syncFromLocation);

function resolveNextSearch(rawQuery: string | undefined): string {
  const params = new URLSearchParams(window.location.search);
  params.delete('tab');
  if (rawQuery !== undefined) {
    const incoming = new URLSearchParams(rawQuery);
    incoming.forEach((value, key) => {
      params.set(key, value);
    });
  }
  const encoded = params.toString();
  return encoded ? `?${encoded}` : '';
}

export function navigate(to: string, replace = false) {
  const qIndex = to.indexOf('?');
  const rawPath = qIndex >= 0 ? to.slice(0, qIndex) : to;
  const rawQuery = qIndex >= 0 ? to.slice(qIndex + 1).split('#')[0] : undefined;
  const next = normalizePathname(rawPath);
  const search = resolveNextSearch(rawQuery);
  if (next === state.pathname && search === state.search) return;
  if (replace) {
    window.history.replaceState({ __scdIdx: state.index }, '', `${next}${search}`);
    state = { ...state, pathname: next, search };
  } else {
    const nextIdx = state.index + 1;
    window.history.pushState({ __scdIdx: nextIdx }, '', `${next}${search}`);
    state = { pathname: next, search, index: nextIdx, length: nextIdx + 1 };
  }
  notify();
}

export function goBack() {
  if (state.index > 0) window.history.back();
}

export function goForward() {
  if (state.index + 1 < state.length) window.history.forward();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function usePathname(): string {
  return useSyncExternalStore(
    subscribe,
    () => state.pathname,
    () => state.pathname,
  );
}

export function useSearch(): string {
  return useSyncExternalStore(
    subscribe,
    () => state.search,
    () => state.search,
  );
}

export function useRoute(): RouteMatch {
  const pathname = usePathname();
  return matchRoute(pathname);
}

export function useCanGoBack(): boolean {
  return useSyncExternalStore(
    subscribe,
    () => state.index > 0,
    () => false,
  );
}

export function useCanGoForward(): boolean {
  return useSyncExternalStore(
    subscribe,
    () => state.index + 1 < state.length,
    () => false,
  );
}

export function isRouteActive(
  pathname: string,
  search: string,
  to: string,
  exact = false,
): boolean {
  const qIndex = to.indexOf('?');
  const target = normalizePathname(qIndex >= 0 ? to.slice(0, qIndex) : to);
  const expectedQuery = qIndex >= 0 ? to.slice(qIndex + 1).split('#')[0] : null;
  const pathMatch = exact
    ? pathname === target
    : pathname === target || pathname.startsWith(`${target}/`);
  if (!pathMatch || !expectedQuery) return pathMatch;
  const cur = new URLSearchParams(search);
  const req = new URLSearchParams(expectedQuery);
  for (const [key, val] of req) {
    if (cur.get(key) !== val) return false;
  }
  return true;
}

export function useIsRouteActive(to: string, exact = false): boolean {
  return useSyncExternalStore(
    subscribe,
    () => isRouteActive(state.pathname, state.search, to, exact),
    () => false,
  );
}
