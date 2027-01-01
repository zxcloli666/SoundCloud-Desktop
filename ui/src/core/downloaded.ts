import { useSlice } from './useSlice';

const EMPTY: readonly string[] = [];

type CachedSet = { source: readonly string[]; set: ReadonlySet<string> };

let cached: CachedSet | null = null;

function setOf(source: readonly string[]): ReadonlySet<string> {
  if (cached?.source === source) return cached.set;
  const set = new Set(source);
  cached = { source, set };
  return set;
}

export function useDownloadedSet(): ReadonlySet<string> {
  const urns = useSlice('cache.saved', (saved) => saved?.urns ?? EMPTY);
  return setOf(urns);
}

export function useIsDownloaded(urn: string | null | undefined): boolean {
  const set = useDownloadedSet();
  return Boolean(urn && set.has(urn));
}
