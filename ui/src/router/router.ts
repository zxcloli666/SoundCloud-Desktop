import { useSyncExternalStore } from 'react';
import { matchRoute, normalizePathname, type RouteMatch } from './routes';

type NavState = {
  pathname: string;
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
  index: readIndex(),
  length: readIndex() + 1,
};

function notify() {
  for (const listener of listeners) listener();
}

function syncFromLocation() {
  const pathname = normalizePathname(window.location.pathname);
  const index = readIndex();
  const length = Math.max(state.length, index + 1);
  if (pathname === state.pathname && index === state.index && length === state.length) return;
  state = { pathname, index, length };
  notify();
}

window.addEventListener('popstate', syncFromLocation);

export function navigate(to: string, replace = false) {
  const next = normalizePathname(to);
  const search = window.location.search;
  if (next === state.pathname) return;
  if (replace) {
    window.history.replaceState({ __scdIdx: state.index }, '', `${next}${search}`);
    state = { ...state, pathname: next };
  } else {
    const nextIdx = state.index + 1;
    window.history.pushState({ __scdIdx: nextIdx }, '', `${next}${search}`);
    state = { pathname: next, index: nextIdx, length: nextIdx + 1 };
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

export function useIsRouteActive(to: string, exact = false): boolean {
  const target = normalizePathname(to);
  return useSyncExternalStore(
    subscribe,
    () =>
      exact
        ? state.pathname === target
        : state.pathname === target || state.pathname.startsWith(`${target}/`),
    () => false,
  );
}
