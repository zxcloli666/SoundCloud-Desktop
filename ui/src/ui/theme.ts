import { useEffect, useRef } from 'react';
import { isPageVisible, subscribeVisibility, useSlice } from '../core';
import type { LookSlice } from '../core/gen/rpc';

function sameLook(a: LookSlice | undefined, b: LookSlice | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (
    a.scheme !== b.scheme ||
    a.perf_mode !== b.perf_mode ||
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

let lastAppliedKeys: string[] = [];

export function applyThemeLook(look: LookSlice | undefined) {
  const root = document.documentElement;
  const scheme = look?.scheme ?? 'dark';
  const perf = look?.perf_mode ?? 'beauty';
  if (root.dataset.scheme !== scheme) root.dataset.scheme = scheme;
  if (root.dataset.perf !== perf) root.dataset.perf = perf;
  for (const key of lastAppliedKeys) {
    if (!look || !(key in look.vars)) {
      root.style.removeProperty(key);
    }
  }
  const nextKeys: string[] = [];
  if (look) {
    for (const [key, value] of Object.entries(look.vars)) {
      if (root.style.getPropertyValue(key) !== value) {
        root.style.setProperty(key, value);
      }
      nextKeys.push(key);
    }
  }
  lastAppliedKeys = nextKeys;
}

export function useThemeLook() {
  const look = useSlice('themes.look', (value) => value, sameLook);
  const lastRef = useRef<LookSlice | undefined>(undefined);

  useEffect(() => {
    if (sameLook(lastRef.current, look) && lastAppliedKeys.length > 0) return;
    lastRef.current = look;
    applyThemeLook(look);
  }, [look]);

  useEffect(() => {
    const apply = (visible: boolean) => {
      if (!visible) document.documentElement.dataset.appHidden = '1';
      else delete document.documentElement.dataset.appHidden;
    };
    apply(isPageVisible());
    return subscribeVisibility(apply);
  }, []);

  useEffect(() => {
    const applyFocus = () => {
      if (document.hasFocus()) delete document.documentElement.dataset.appIdle;
      else document.documentElement.dataset.appIdle = '1';
    };
    applyFocus();
    window.addEventListener('focus', applyFocus);
    window.addEventListener('blur', applyFocus);
    return () => {
      window.removeEventListener('focus', applyFocus);
      window.removeEventListener('blur', applyFocus);
    };
  }, []);
}
