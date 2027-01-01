import { type RefObject, useCallback, useEffect, useRef, useState } from 'react';
import type { MobilePullState } from './MobileNowPlaying';

const PULL_IDLE_MS = 320;

export function usePlayerPull(
  hasTrack: boolean,
  setExpanded: (open: boolean) => void,
  rootRef: RefObject<HTMLDivElement | null>,
) {
  const [state, setState] = useState<MobilePullState>('idle');
  const stateRef = useRef<MobilePullState>(state);
  stateRef.current = state;
  const distanceRef = useRef(0);
  const timerRef = useRef<number | null>(null);

  const cancelTimer = useCallback(() => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
  }, []);

  const scheduleIdle = useCallback(() => {
    cancelTimer();
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      distanceRef.current = 0;
      setState('idle');
    }, PULL_IDLE_MS);
  }, [cancelTimer]);

  const paintDragging = useCallback(
    (distance: number) => {
      const root = rootRef.current;
      if (!root) return;
      root.style.transform = distance > 0 ? `translate3d(0, calc(100% - ${distance}px), 0)` : '';
    },
    [rootRef],
  );

  const clearRootTransform = useCallback(() => {
    rootRef.current?.style.removeProperty('transform');
  }, [rootRef]);

  const onPull = useCallback(
    (offset: number, phase: 'move' | 'release' | 'cancel') => {
      const distance = Math.min(window.innerHeight, Math.max(0, -offset));
      if (phase === 'move') {
        cancelTimer();
        distanceRef.current = distance;
        if (distance > 0) {
          if (stateRef.current === 'dragging') {
            // Pointer moves update only the compositor transform; a full React
            // render of the player overlay per move is too expensive on mobile.
            paintDragging(distance);
          } else {
            stateRef.current = 'dragging';
            setState('dragging');
          }
        } else if (stateRef.current !== 'idle') {
          stateRef.current = 'idle';
          setState('idle');
        }
        return;
      }
      if (phase === 'release') {
        const threshold = Math.min(120, window.innerHeight * 0.18);
        if (distance >= threshold) {
          cancelTimer();
          distanceRef.current = 0;
          stateRef.current = 'idle';
          clearRootTransform();
          setExpanded(true);
          setState('idle');
        } else if (distance > 0) {
          distanceRef.current = distance;
          stateRef.current = 'closing';
          setState('closing');
          scheduleIdle();
        } else {
          distanceRef.current = 0;
          stateRef.current = 'idle';
          setState('idle');
        }
        return;
      }
      if (stateRef.current === 'dragging' && distanceRef.current > 0) {
        stateRef.current = 'closing';
        setState('closing');
        scheduleIdle();
      } else {
        distanceRef.current = 0;
        stateRef.current = 'idle';
        setState('idle');
      }
    },
    [cancelTimer, clearRootTransform, paintDragging, scheduleIdle, setExpanded],
  );

  useEffect(() => {
    if (hasTrack) return;
    distanceRef.current = 0;
    stateRef.current = 'idle';
    setState('idle');
    clearRootTransform();
    cancelTimer();
  }, [hasTrack, cancelTimer, clearRootTransform]);

  useEffect(() => cancelTimer, [cancelTimer]);

  return { pullState: state, pullDistanceRef: distanceRef, onPull };
}
