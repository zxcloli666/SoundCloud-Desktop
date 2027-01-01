import { useSyncExternalStore } from 'react';

const listeners = new Set<() => void>();
let open = false;

export function setMobilePlayerOpen(next: boolean): void {
  if (open === next) return;
  open = next;
  for (const listener of listeners) listener();
}

export function isMobilePlayerOpen(): boolean {
  return open;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useMobilePlayerOpen(): boolean {
  return useSyncExternalStore(subscribe, isMobilePlayerOpen, () => false);
}
