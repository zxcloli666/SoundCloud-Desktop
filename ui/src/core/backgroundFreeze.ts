import { createContext } from 'react';

let frozen = false;
const listeners = new Set<() => void>();

/** Marks components that live behind the opaque fullscreen mobile player. */
export const BackgroundScope = createContext(false);

export function isBackgroundFrozen(): boolean {
  return frozen;
}

export function setBackgroundFrozen(next: boolean): void {
  if (frozen === next) return;
  frozen = next;
  for (const listener of [...listeners]) listener();
}

export function subscribeBackgroundFreeze(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
