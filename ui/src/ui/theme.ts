import { useEffect, useRef } from 'react';
import { useSlice } from '../core';
import type { LookSlice } from '../core/gen/rpc';

function sameLook(a: LookSlice | undefined, b: LookSlice | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (
    a.scheme !== b.scheme ||
    a.perfMode !== b.perfMode ||
    a.accent !== b.accent ||
    a.bg !== b.bg
  ) {
    return false;
  }
  const ak = Object.keys(a.vars);
  const bk = Object.keys(b.vars);
  if (ak.length !== bk.length) return false;
  return ak.every((key) => a.vars[key] === b.vars[key]);
}

export function useThemeLook() {
  const look = useSlice('themes.look', (value) => value, sameLook);
  const appliedKeys = useRef<string[]>([]);

  useEffect(() => {
    const root = document.documentElement;
    root.dataset.scheme = look?.scheme ?? 'dark';
    root.dataset.perf = look?.perfMode ?? 'beauty';
    for (const key of appliedKeys.current) {
      if (!look || !(key in look.vars)) {
        root.style.removeProperty(key);
      }
    }
    const nextKeys: string[] = [];
    if (look) {
      for (const [key, value] of Object.entries(look.vars)) {
        root.style.setProperty(key, value);
        nextKeys.push(key);
      }
    }
    appliedKeys.current = nextKeys;
  }, [look]);

  useEffect(() => {
    const sync = () => {
      const hidden = document.visibilityState === 'hidden';
      if (hidden) document.documentElement.dataset.appHidden = '1';
      else delete document.documentElement.dataset.appHidden;
    };
    sync();
    document.addEventListener('visibilitychange', sync);
    return () => {
      document.removeEventListener('visibilitychange', sync);
    };
  }, []);
}
