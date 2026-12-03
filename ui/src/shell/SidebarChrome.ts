import { useSyncExternalStore } from 'react';
import { useSlice } from '../core';
import type { LayoutEntry } from '../core/gen/rpc';

const NARROW_QUERY = '(max-width: 899px)';

export function sidebarWidth(collapsed: boolean): number {
  return collapsed ? 56 : 196;
}

function subscribeNarrow(notify: () => void): () => void {
  const mql = window.matchMedia(NARROW_QUERY);
  mql.addEventListener('change', notify);
  return () => mql.removeEventListener('change', notify);
}

export function useNarrowWindow(): boolean {
  return useSyncExternalStore(
    subscribeNarrow,
    () => window.matchMedia(NARROW_QUERY).matches,
    () => false,
  );
}

export function useSidebarCollapsed(): boolean {
  const narrow = useNarrowWindow();
  const stored = useSlice('settings.desktop', (s) => s?.sidebarCollapsed ?? false);
  return narrow || stored;
}

export const DEFAULT_SIDEBAR_IDS = [
  'home',
  'moments',
  'search',
  'discover',
  'library',
  'chats',
  'offline',
] as const;

export const DEFAULT_QUICK_IDS = [
  'history',
  'likes',
  'superlikes',
  'playlists',
  'following',
  'stats',
  'dislikes',
] as const;

export function resolveLayoutIds(
  entries: readonly LayoutEntry[] | undefined,
  defaults: readonly string[],
  defaultVisible: readonly string[],
): { visible: string[]; hidden: string[] } {
  if (!entries || entries.length === 0) {
    const visibleSet = new Set(defaultVisible);
    return {
      visible: defaults.filter((id) => visibleSet.has(id)),
      hidden: defaults.filter((id) => !visibleSet.has(id)),
    };
  }
  const visible: string[] = [];
  const hidden: string[] = [];
  const seen = new Set<string>();
  for (const entry of entries) {
    if (entry.id === 'rest' || !defaults.includes(entry.id)) continue;
    seen.add(entry.id);
    if (entry.hidden) hidden.push(entry.id);
    else visible.push(entry.id);
  }
  for (const id of defaults) {
    if (!seen.has(id)) {
      if (defaultVisible.includes(id)) visible.push(id);
      else hidden.push(id);
    }
  }
  return { visible, hidden };
}
