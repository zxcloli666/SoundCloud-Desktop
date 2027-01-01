import {
  type KeyboardEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { useSlice } from '../core';
import type { PlayerClock, PlayerDeck } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { isPageVisible, nextVisibleFrame, useVisibleRaf } from '../core/visibility';
import { extrapolatePosition, type PendingSeek, resolvePendingSeek } from './clock';
import {
  clampPos,
  createSeekPaintCache,
  createSeekRefs,
  paintSeek,
  ratioFromClientX,
  seekTargets,
} from './seekPaint';

const WHEEL_COMMIT_MS = 180;
const LIGHT_FRAME_MS = 66;

export type SeekControllerArgs = {
  trackUrn?: string | null;
  clock: PlayerClock | undefined;
  liveClock: boolean;
  playing: boolean | undefined;
  durationSec: number;
  disabled: boolean;
  paused?: boolean;
  bars: ReadonlyArray<number> | undefined;
  onSeek: (posSec: number) => void;
};

export function useSeekController({
  trackUrn,
  clock,
  liveClock,
  playing,
  durationSec,
  disabled,
  paused = false,
  bars,
  onSeek,
}: SeekControllerArgs) {
  const refs = useRef(createSeekRefs());
  const paintCacheRef = useRef(createSeekPaintCache());
  const lastMax = useRef<{ track: HTMLElement; value: number } | null>(null);
  const pointerX = useRef(0);
  const pointerFrame = useRef<(() => void) | null>(null);
  const lastRafPaintRef = useRef(0);
  const perfMode = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'full');

  const stateRef = useRef({
    clock: liveClock ? (store.get('player.clock') as PlayerClock | undefined) : clock,
    deckDuration: liveClock
      ? ((store.get('player.deck') as PlayerDeck | undefined)?.duration ?? null)
      : null,
    durationSec,
    disabled,
    onSeek,
    pointerId: null as number | null,
    dragPos: null as number | null,
    wheelPos: null as number | null,
    wheelTimer: null as ReturnType<typeof setTimeout> | null,
    pendingSeek: null as PendingSeek | null,
    hoverRatio: null as number | null,
    showRemaining: false,
  });

  const [showRemaining, setShowRemaining] = useState(false);

  if (!liveClock) stateRef.current.clock = clock;
  if (stateRef.current.durationSec !== durationSec) stateRef.current.deckDuration = null;
  stateRef.current.durationSec = durationSec;
  stateRef.current.disabled = disabled;
  stateRef.current.onSeek = onSeek;
  stateRef.current.showRemaining = showRemaining;

  const effectiveDur = useCallback(() => {
    const s = stateRef.current;
    if (liveClock && s.deckDuration !== null && s.deckDuration > 0) return s.deckDuration;
    return s.durationSec;
  }, [liveClock]);

  const commitSeek = useCallback((target: number) => {
    const s = stateRef.current;
    s.pendingSeek = {
      pos: target,
      setAtMs: Date.now(),
      clockAtMs: s.clock?.at ?? 0,
    };
    s.onSeek(target);
  }, []);

  const paint = useCallback(
    (nowMs: number) => {
      const r = refs.current;
      const s = stateRef.current;
      const dur = effectiveDur();
      const max = Math.round(dur);
      if (r.track && (lastMax.current?.track !== r.track || lastMax.current.value !== max)) {
        r.track.setAttribute('aria-valuemax', String(max));
        lastMax.current = { track: r.track, value: max };
      }
      const overridePos = s.dragPos ?? s.wheelPos ?? resolvePendingSeek(s, nowMs, dur);
      paintSeek(
        seekTargets(r),
        {
          clock: s.clock,
          durationSec: dur,
          overridePos,
          hoverRatio: s.hoverRatio,
          showRemaining: s.showRemaining,
          disabled: s.disabled,
          nowMs,
        },
        paintCacheRef.current,
      );
    },
    [effectiveDur],
  );

  const releaseCapture = useCallback(() => {
    const s = stateRef.current;
    const pid = s.pointerId;
    s.pointerId = null;
    const track = refs.current.track;
    if (pid !== null && track?.hasPointerCapture?.(pid)) {
      track.releasePointerCapture(pid);
    }
  }, []);

  const cancelWheel = useCallback(() => {
    const s = stateRef.current;
    if (s.wheelTimer !== null) clearTimeout(s.wheelTimer);
    s.wheelTimer = null;
    s.wheelPos = null;
  }, []);

  const cancelPointer = useCallback(() => {
    pointerFrame.current?.();
    pointerFrame.current = null;
  }, []);

  const setHover = useCallback(
    (ratio: number | null) => {
      stateRef.current.hoverRatio = ratio;
      paint(Date.now());
    },
    [paint],
  );

  useEffect(() => {
    if (!liveClock || paused) return;
    const syncClock = () => {
      stateRef.current.clock = store.get('player.clock') as PlayerClock | undefined;
      paint(Date.now());
    };
    const syncDeck = () => {
      const deck = store.get('player.deck') as PlayerDeck | undefined;
      stateRef.current.deckDuration = deck?.duration ?? null;
      const busy = Boolean(deck?.loading) && !stateRef.current.clock?.playing;
      refs.current.bars?.classList.toggle('is-loading', Boolean(deck?.loading));
      if (refs.current.playhead) refs.current.playhead.hidden = busy;
      paint(Date.now());
    };
    syncClock();
    syncDeck();
    const stopClock = store.listen('player.clock', syncClock);
    const releaseClock = socket.hold('player.clock');
    const stopDeck = store.listen('player.deck', syncDeck);
    const releaseDeck = socket.hold('player.deck');
    return () => {
      stopClock();
      releaseClock();
      stopDeck();
      releaseDeck();
    };
  }, [liveClock, paused, paint]);

  const isPlaying = liveClock ? Boolean(playing) : Boolean(clock?.playing);

  useEffect(() => {
    void clock;
    void bars;
    void durationSec;
    void disabled;
    void showRemaining;
    if (!paused && isPageVisible()) paint(Date.now());
  }, [clock, durationSec, disabled, paused, bars, showRemaining, paint]);

  useVisibleRaf(
    !disabled && isPlaying && !paused,
    (now) => {
      const throttled =
        perfMode === 'light' ||
        (typeof document !== 'undefined' &&
          typeof document.hasFocus === 'function' &&
          !document.hasFocus());
      if (throttled && now - lastRafPaintRef.current < LIGHT_FRAME_MS) return;
      lastRafPaintRef.current = now;
      paint(Date.now());
    },
    {
      onShow: () => {
        lastRafPaintRef.current = 0;
        paint(Date.now());
      },
    },
  );

  useEffect(() => {
    const barsEl = refs.current.bars;
    if (!barsEl) return;
    if (typeof ResizeObserver === 'undefined') {
      return nextVisibleFrame(() => {
        const cache = paintCacheRef.current;
        cache.barsWidthEl = barsEl;
        cache.barsWidth = barsEl.clientWidth;
        if (!paused) paint(Date.now());
      });
    }
    const ro = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (entry) {
        const cache = paintCacheRef.current;
        cache.barsWidthEl = barsEl;
        cache.barsWidth = entry.contentRect.width;
      }
      if (!paused) paint(Date.now());
    });
    ro.observe(barsEl);
    return () => ro.disconnect();
  }, [paint, paused]);

  useLayoutEffect(() => {
    void trackUrn;
    if (disabled) return;
    return () => {
      cancelPointer();
      cancelWheel();
      releaseCapture();
      const s = stateRef.current;
      s.dragPos = s.pendingSeek = s.hoverRatio = null;
    };
  }, [cancelPointer, cancelWheel, releaseCapture, disabled, trackUrn]);

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    cancelPointer();
    const track = refs.current.track;
    const dur = effectiveDur();
    if (disabled || dur <= 0 || event.button !== 0 || !track) return;
    event.preventDefault();
    cancelWheel();
    track.setPointerCapture(event.pointerId);
    stateRef.current.pointerId = event.pointerId;
    const ratio = ratioFromClientX(track, event.clientX);
    stateRef.current.dragPos = ratio * dur;
    setHover(ratio);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const track = refs.current.track;
    const dur = effectiveDur();
    if (disabled || dur <= 0 || !track) return;
    pointerX.current = event.clientX;
    if (pointerFrame.current) return;
    pointerFrame.current = nextVisibleFrame(() => {
      pointerFrame.current = null;
      if (refs.current.track !== track || stateRef.current.disabled) return;
      const ratio = ratioFromClientX(track, pointerX.current);
      if (stateRef.current.dragPos !== null) stateRef.current.dragPos = ratio * effectiveDur();
      setHover(ratio);
    });
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    cancelPointer();
    const pos = stateRef.current.dragPos;
    if (pos === null) return;
    stateRef.current.dragPos = null;
    stateRef.current.pointerId = null;
    if (refs.current.track?.hasPointerCapture?.(event.pointerId)) {
      refs.current.track.releasePointerCapture(event.pointerId);
    }
    const track = refs.current.track;
    const ratio = track ? ratioFromClientX(track, event.clientX) : null;
    if (!disabled && ratio !== null && effectiveDur() > 0) commitSeek(ratio * effectiveDur());
    setHover(event.pointerType !== 'touch' ? ratio : null);
  };

  const cancelDrag = () => {
    cancelPointer();
    releaseCapture();
    if (stateRef.current.dragPos === null) return;
    stateRef.current.dragPos = null;
    setHover(null);
  };

  const onPointerLeave = () => {
    cancelPointer();
    if (stateRef.current.dragPos === null) setHover(null);
  };

  const onWheel = useCallback(
    (event: WheelEvent) => {
      if (event.ctrlKey || event.metaKey) return;
      const s = stateRef.current;
      const dur = effectiveDur();
      if (s.disabled || dur <= 0) return;
      event.preventDefault();
      if (s.dragPos !== null || (!event.deltaX && !event.deltaY)) return;
      const step = event.shiftKey ? 1 : 5;
      const dir = Math.sign(-event.deltaY || event.deltaX);
      const next = clampPos(
        (s.wheelPos ??
          resolvePendingSeek(s, Date.now(), dur) ??
          extrapolatePosition(s.clock, dur)) +
          dir * step,
        dur,
      );
      s.wheelPos = next;
      setHover(next / dur);
      if (s.wheelTimer !== null) clearTimeout(s.wheelTimer);
      s.wheelTimer = setTimeout(() => {
        const target = s.wheelPos;
        s.wheelPos = null;
        s.wheelTimer = null;
        if (target !== null) commitSeek(target);
        setHover(null);
      }, WHEEL_COMMIT_MS);
    },
    [effectiveDur, setHover, commitSeek],
  );

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const dur = effectiveDur();
    if (disabled || dur <= 0) return;
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    event.stopPropagation();
    const step = event.shiftKey ? 15 : 5;
    const dir = event.key === 'ArrowRight' ? 1 : -1;
    const s = stateRef.current;
    if (s.dragPos !== null) return;
    const cur =
      s.wheelPos ?? resolvePendingSeek(s, Date.now(), dur) ?? extrapolatePosition(s.clock, dur);
    cancelWheel();
    s.hoverRatio = null;
    commitSeek(clampPos(cur + dir * step, dur));
    paint(Date.now());
  };

  return {
    refs,
    initialPos: extrapolatePosition(stateRef.current.clock, durationSec),
    toggleShowRemaining: () => setShowRemaining((prev) => !prev),
    onWheel,
    handlers: {
      onPointerDown,
      onPointerMove,
      onPointerUp,
      onPointerCancel: cancelDrag,
      onLostPointerCapture: cancelDrag,
      onPointerLeave,
      onKeyDown,
    },
  };
}
