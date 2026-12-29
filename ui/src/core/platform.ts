import { useSyncExternalStore } from 'react';

const ANDROID_RE = /Android/i;

const ANDROID_INFO = { mobile: true, os: 'android' } as const;
const DESKTOP_INFO = { mobile: false, os: 'desktop' } as const;

export type PlatformInfo = typeof ANDROID_INFO | typeof DESKTOP_INFO;

function readUserAgent(): string {
  if (typeof navigator === 'undefined') return '';
  return navigator.userAgent ?? '';
}

export function isAndroidUa(ua: string): boolean {
  return ANDROID_RE.test(ua);
}

let android = isAndroidUa(readUserAgent());
const listeners = new Set<() => void>();

export function isAndroidPlatform(): boolean {
  return android;
}

export function setPlatformAndroid(next: boolean) {
  if (next === android) return;
  android = next;
  for (const listener of listeners) listener();
}

export function subscribePlatform(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function usePlatform(): PlatformInfo {
  return useSyncExternalStore(subscribePlatform, isAndroidPlatform, isAndroidPlatform)
    ? ANDROID_INFO
    : DESKTOP_INFO;
}
