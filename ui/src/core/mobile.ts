import { useSyncExternalStore } from 'react';
import { isAndroidPlatform, subscribePlatform } from './platform';

const STORAGE_KEY = 'scd.mobile_ui';

export const MOBILE_TAB_BAR_HEIGHT = 56;
export const MOBILE_TAB_BAR_MARGIN = 10;
export const MOBILE_PLAYER_MARGIN = 10;
export const MOBILE_DOCK_SPACE =
  MOBILE_TAB_BAR_HEIGHT + MOBILE_TAB_BAR_MARGIN + MOBILE_PLAYER_MARGIN;

const listeners = new Set<() => void>();

function readStored(): boolean {
  if (typeof window === 'undefined') return false;
  try {
    return window.localStorage.getItem(STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

let platformMobile = isAndroidPlatform();
let mobile = readStored();

function effective(): boolean {
  return platformMobile || mobile;
}

function applyDom(next: boolean) {
  if (typeof document === 'undefined') return;
  const root = document.documentElement as HTMLElement | undefined;
  if (!root) return;
  if (next) root.dataset.mobile = '';
  else delete root.dataset.mobile;
}

applyDom(effective());

subscribePlatform(() => {
  const next = isAndroidPlatform();
  if (next === platformMobile) return;
  platformMobile = next;
  applyDom(effective());
  for (const listener of listeners) listener();
});

export function isMobileUi(): boolean {
  return effective();
}

export function setMobileUi(next: boolean) {
  if (next === mobile) return;
  mobile = next;
  try {
    if (next) window.localStorage.setItem(STORAGE_KEY, '1');
    else window.localStorage.removeItem(STORAGE_KEY);
  } catch {
    // storage can be unavailable in locked-down webviews
  }
  applyDom(effective());
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useMobileUi(): boolean {
  return useSyncExternalStore(subscribe, effective, effective);
}
