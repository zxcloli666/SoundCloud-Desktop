import {
  type KeyboardEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type WheelEvent,
} from 'react';
import type { PlayerClock, PlayerDeck } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { isPageVisible, useVisibleRaf } from '../core/visibility';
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
export type SeekControllerArgs = {
  clock: PlayerClock | undefined;
  liveClock: boolean;
  playing: boolean | undefined;
  durationSec: number;
  disabled: boolean;
  bars: ReadonlyArray<number> | undefined;
  onSeek: (posSec: number) => void;
};

export function useSeekController({
  clock,
  liveClock,
  playing,
  durationSec,
  disabled,
  bars,
  onSeek,
}: SeekControllerArgs) {
  const refs = useRef(createSeekRefs());
  const paintCacheRef = useRef(createSeekPaintCache());

  const stateRef = useRef({
    clock: liveClock ? (store.get('player.clock') as PlayerClock | undefined) : clock,
    deckDuration: liveClock
      ? ((store.get('player.deck') as PlayerDeck | undefined)?.duration ?? null)
      : null,
    durationSec,
    disabled,
    dragPos: null as number | null,
    wheelPos: null as number | null,
    wheelTimer: null as ReturnType<typeof setTimeout> | null,
    pendingSeek: null as PendingSeek | null,
    hoverRatio: null as number | null,
    showRemaining: false,
  });

  const [showRemaining, setShowRemaining] = useState(false);

  const effectiveDur = () => {
    const s = stateRef.current;
    if (liveClock && s.deckDuration !== null && s.deckDuration > 0) return s.deckDuration;
    return s.durationSec;
  };

  if (!liveClock) stateRef.current.clock = clock;
  if (stateRef.current.durationSec !== durationSec) stateRef.current.deckDuration = null;
  stateRef.current.durationSec = durationSec;
  stateRef.current.disabled = disabled;
  stateRef.current.showRemaining = showRemaining;

  const commitSeek = (target: number) => {
    const s = stateRef.current;
    s.pendingSeek = {
      pos: target,
      setAtMs: Date.now(),
      clockAtMs: s.clock?.at ?? 0,
    };
    onSeek(target);
  };

  const paint = useCallback(
    (nowMs: number) => {
      const r = refs.current;
      const s = stateRef.current;
      const dur =
        liveClock && s.deckDuration !== null && s.deckDuration > 0 ? s.deckDuration : s.durationSec;
      if (r.track) r.track.setAttribute('aria-valuemax', String(Math.round(dur)));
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
    [liveClock],
  );

  useEffect(() => {
    if (!liveClock) return;
    const syncClock = () => {
      stateRef.current.clock = store.get('player.clock') as PlayerClock | undefined;
      paint(Date.now());
    };
    const syncDeck = () => {
      const deck = store.get('player.deck') as PlayerDeck | undefined;
      stateRef.current.deckDuration = deck?.duration ?? null;
      const busy = Boolean(deck?.loading);
      refs.current.bars?.classList.toggle('is-loading', busy);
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
  }, [liveClock, paint]);

  const isPlaying = liveClock ? Boolean(playing) : Boolean(clock?.playing);

  useEffect(() => {
    void clock;
    void bars;
    void durationSec;
    void disabled;
    void showRemaining;
    if (isPageVisible()) paint(Date.now());
  }, [clock, durationSec, disabled, bars, showRemaining, paint]);

  useVisibleRaf(!disabled && isPlaying, () => paint(Date.now()), {
    onShow: () => paint(Date.now()),
  });

  const cancelWheel = useCallback(() => {
    const s = stateRef.current;
    if (s.wheelTimer !== null) clearTimeout(s.wheelTimer);
    s.wheelTimer = s.wheelPos = null;
  }, []);

  useLayoutEffect(() => {
    if (disabled) return;
    return () => {
      cancelWheel();
      const s = stateRef.current;
      s.dragPos = s.pendingSeek = s.hoverRatio = null;
    };
  }, [cancelWheel, disabled]);

  const setHover = (ratio: number | null) => {
    stateRef.current.hoverRatio = ratio;
    paint(Date.now());
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    const track = refs.current.track;
    const dur = effectiveDur();
    if (disabled || dur <= 0 || event.button !== 0 || !track) return;
    event.preventDefault();
    cancelWheel();
    track.setPointerCapture(event.pointerId);
    const ratio = ratioFromClientX(track, event.clientX);
    stateRef.current.dragPos = ratio * dur;
    setHover(ratio);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const track = refs.current.track;
    const dur = effectiveDur();
    if (disabled || dur <= 0 || !track) return;
    const ratio = ratioFromClientX(track, event.clientX);
    if (stateRef.current.dragPos !== null) stateRef.current.dragPos = ratio * dur;
    setHover(ratio);
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    const pos = stateRef.current.dragPos;
    if (pos === null) return;
    stateRef.current.dragPos = null;
    if (refs.current.track?.hasPointerCapture(event.pointerId)) {
      refs.current.track.releasePointerCapture(event.pointerId);
    }
    const track = refs.current.track;
    if (!disabled && track && effectiveDur() > 0)
      commitSeek(ratioFromClientX(track, event.clientX) * effectiveDur());
    setHover(null);
  };

  const cancelDrag = () => {
    if (stateRef.current.dragPos === null) return;
    stateRef.current.dragPos = null;
    setHover(null);
  };

  const onPointerLeave = () => {
    if (stateRef.current.dragPos === null) setHover(null);
  };

  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    const dur = effectiveDur();
    if (disabled || dur <= 0) return;
    event.preventDefault();
    const s = stateRef.current;
    if (s.dragPos !== null || (!event.deltaX && !event.deltaY)) return;
    const step = event.shiftKey ? 1 : 5;
    const dir = event.deltaY < 0 || event.deltaX > 0 ? 1 : -1;
    const next = clampPos(
      (s.wheelPos ?? resolvePendingSeek(s, Date.now(), dur) ?? extrapolatePosition(s.clock, dur)) +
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
  };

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
    handlers: {
      onPointerDown,
      onPointerMove,
      onPointerUp,
      onPointerCancel: cancelDrag,
      onLostPointerCapture: cancelDrag,
      onPointerLeave,
      onWheel,
      onKeyDown,
    },
  };
}
