import { useCallback, useLayoutEffect, useRef } from 'react';
import { isPageVisible, rpc } from '../core';

export function useDiscoverPreview(urn: string | null) {
  const timer = useRef<number | null>(null);
  const active = useRef(false);
  const onLeave = useCallback(() => {
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = null;
    if (!active.current) return;
    active.current = false;
    void rpc('ui.hover_track', { urn: null, preview: false, hard: false }).catch(() => {});
  }, []);
  const onEnter = useCallback(() => {
    if (!urn || timer.current !== null || active.current) return;
    timer.current = window.setTimeout(() => {
      timer.current = null;
      if (!isPageVisible()) return;
      active.current = true;
      void rpc('ui.hover_track', { urn, preview: true, hard: false }).catch(() => {});
    }, 90);
  }, [urn]);
  useLayoutEffect(() => {
    void urn;
    return onLeave;
  }, [urn, onLeave]);
  return { onEnter, onLeave };
}
