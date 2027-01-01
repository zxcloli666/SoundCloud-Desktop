import { type RefObject, useEffect } from 'react';
import { isPageVisible, subscribeVisibility } from '../core';
import type { PlayerLoadView, PlayerNow } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';

export function usePlayerDockStatus(dockRef: RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    const syncPlaying = () => {
      const now = store.get('player.now') as PlayerNow | undefined;
      const active = Boolean(now?.playing) && isPageVisible();
      dock.dataset.playing = active ? 'true' : 'false';
    };
    const syncLoading = () => {
      const load = store.get('ui.player_load') as PlayerLoadView | undefined;
      dock.classList.toggle('is-loading', load?.percent != null);
    };
    syncPlaying();
    syncLoading();
    const stop = store.listen('player.now', syncPlaying);
    const release = socket.hold('player.now');
    const stopLoad = store.listen('ui.player_load', syncLoading);
    const releaseLoad = socket.hold('ui.player_load');
    const stopVisibility = subscribeVisibility(syncPlaying);
    return () => {
      stop();
      release();
      stopLoad();
      releaseLoad();
      stopVisibility();
    };
  }, [dockRef]);
}

export function usePlayerDockHeight(
  dockRef: RefObject<HTMLDivElement | null>,
  extraHeight: number,
  hiddenHeight: number | null = null,
) {
  useEffect(() => {
    const dock = dockRef.current;
    if (!dock) return;
    const style = document.documentElement.style;
    let last = '';
    const clear = () => {
      if (last && style.getPropertyValue('--dock-height') === last) {
        style.removeProperty('--dock-height');
      }
    };
    if (hiddenHeight !== null) {
      last = `${Math.round(hiddenHeight)}px`;
      if (style.getPropertyValue('--dock-height') !== last) {
        style.setProperty('--dock-height', last);
      }
      return clear;
    }
    const apply = (rawHeight: number) => {
      const h = Math.round(rawHeight + extraHeight);
      const next = `${h}px`;
      if (next === last) return;
      const current = style.getPropertyValue('--dock-height');
      if (!current && h === 110) {
        last = next;
        return;
      }
      if (current !== next) {
        style.setProperty('--dock-height', next);
      }
      last = next;
    };
    const ro = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const boxHeight = entry.borderBoxSize?.[0]?.blockSize ?? entry.contentRect.height;
      if (boxHeight > 0) apply(boxHeight);
    });
    ro.observe(dock);
    return () => {
      ro.disconnect();
      clear();
    };
  }, [dockRef, extraHeight, hiddenHeight]);
}
