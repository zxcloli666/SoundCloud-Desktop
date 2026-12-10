import type { Families, JsonValue, SliceMsg, Slices, SnapshotMsg } from './gen/rpc';

export type Values = Slices & {
  [K in keyof Families & string as `${K}${string}`]: Families[K];
};

export type SliceKey = keyof Values;

type Entry = { version: number; value: JsonValue };

const entries = new Map<string, Entry>();
const listeners = new Map<string, Set<() => void>>();

function notify(key: string) {
  for (const listener of listeners.get(key) ?? []) listener();
}

export function get(key: string): JsonValue | undefined {
  return entries.get(key)?.value;
}

export function listen(key: string, listener: () => void): () => void {
  let set = listeners.get(key);
  if (!set) {
    set = new Set();
    listeners.set(key, set);
  }
  set.add(listener);
  return () => {
    set.delete(listener);
    if (set.size === 0) listeners.delete(key);
  };
}

export function apply(slice: SliceMsg) {
  const current = entries.get(slice.key);
  if (current && slice.version <= current.version) return;
  if (slice.value === null) entries.delete(slice.key);
  else entries.set(slice.key, { version: slice.version, value: slice.value });
  notify(slice.key);
}

function covers(wanted: string, key: string): boolean {
  return wanted.endsWith(':') ? key.startsWith(wanted) : key === wanted;
}

export function replace(snapshot: SnapshotMsg) {
  const changed = new Set<string>();
  const kept = new Set<string>();
  for (const slice of snapshot.slices) {
    kept.add(slice.key);
    if (slice.value === null || entries.get(slice.key)?.version === slice.version) continue;
    entries.set(slice.key, { version: slice.version, value: slice.value });
    changed.add(slice.key);
  }
  for (const key of [...entries.keys()]) {
    if (kept.has(key) || !snapshot.keys.some((wanted) => covers(wanted, key))) continue;
    entries.delete(key);
    changed.add(key);
  }
  for (const key of changed) notify(key);
}

export function forget(gone: string, held: (key: string) => boolean) {
  for (const key of [...entries.keys()]) {
    if (covers(gone, key) && !held(key)) entries.delete(key);
  }
}
