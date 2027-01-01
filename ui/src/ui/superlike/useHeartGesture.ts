import type React from 'react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { subscribeVisibility } from '../../core';

export const HOLD_MS = 500;
const RING_DELAY_MS = 140;
const TAP_SLOP_PX = 12;
export const RING_FILL_MS = HOLD_MS - RING_DELAY_MS;
const BURST_MS = 700;

type HeartPress = {
  pointerId: number;
  x: number;
  y: number;
  touch: boolean;
  moved: boolean;
};

export interface HeartGesture {
  holding: boolean;
  burst: number;
  bursting: boolean;
  handlers: {
    onPointerDown: (e: React.PointerEvent) => void;
    onPointerMove: (e: React.PointerEvent) => void;
    onPointerUp: (e: React.PointerEvent) => void;
    onPointerLeave: () => void;
    onPointerCancel: (e: React.PointerEvent) => void;
    onClick: (e: React.MouseEvent) => void;
  };
}

export function useHeartGesture({
  superliked,
  disabled = false,
  stopPropagation = false,
  onTap,
  onSuperlike,
}: {
  superliked: boolean;
  disabled?: boolean;
  stopPropagation?: boolean;
  onTap?: (e: React.MouseEvent | React.PointerEvent) => void;
  onSuperlike: () => Promise<boolean> | boolean;
}): HeartGesture {
  const [holding, setHolding] = useState(false);
  const [burst, setBurst] = useState(0);
  const [bursting, setBursting] = useState(false);
  const holdTimer = useRef<number | undefined>(undefined);
  const ringTimer = useRef<number | undefined>(undefined);
  const burstTimer = useRef<number | undefined>(undefined);
  const heldRef = useRef(false);
  const pressRef = useRef<HeartPress | null>(null);
  const suppressClickRef = useRef(false);
  const pendingBurstRef = useRef(false);
  const prevSuperRef = useRef(superliked);
  const optsRef = useRef({ disabled, stopPropagation, onTap, onSuperlike });
  optsRef.current = { disabled, stopPropagation, onTap, onSuperlike };

  const triggerBurst = useCallback(() => {
    pendingBurstRef.current = false;
    setBurst((n) => n + 1);
    setBursting(true);
    window.clearTimeout(burstTimer.current);
    burstTimer.current = window.setTimeout(() => setBursting(false), BURST_MS);
  }, []);

  useEffect(() => {
    const prev = prevSuperRef.current;
    prevSuperRef.current = superliked;
    if (!prev && superliked && pendingBurstRef.current) {
      triggerBurst();
    }
  }, [superliked, triggerBurst]);

  const release = useCallback(() => {
    window.clearTimeout(holdTimer.current);
    window.clearTimeout(ringTimer.current);
    holdTimer.current = undefined;
    ringTimer.current = undefined;
    setHolding(false);
  }, []);

  useEffect(() => {
    const offVisibility = subscribeVisibility((visible) => {
      if (!visible) release();
    });
    return () => {
      offVisibility();
      window.clearTimeout(holdTimer.current);
      window.clearTimeout(ringTimer.current);
      window.clearTimeout(burstTimer.current);
    };
  }, [release]);

  const land = useCallback(() => {
    setHolding(false);
    const wasSuper = prevSuperRef.current;
    if (!wasSuper) pendingBurstRef.current = true;
    const out = optsRef.current.onSuperlike();
    if (typeof out === 'boolean') {
      if (out) triggerBurst();
      else pendingBurstRef.current = false;
      return;
    }
    void out.then(
      (ok) => {
        if (!ok) pendingBurstRef.current = false;
        else if (pendingBurstRef.current) triggerBurst();
      },
      () => {
        pendingBurstRef.current = false;
      },
    );
  }, [triggerBurst]);

  const tap = useCallback(
    (e: React.MouseEvent | React.PointerEvent) => {
      if (optsRef.current.onTap) optsRef.current.onTap(e);
      else land();
    },
    [land],
  );

  const handlers = useMemo(
    () => ({
      onPointerDown: (e: React.PointerEvent) => {
        if (e.button !== 0 || optsRef.current.disabled) return;
        if (optsRef.current.stopPropagation) e.stopPropagation();
        suppressClickRef.current = false;
        heldRef.current = false;
        pressRef.current = {
          pointerId: e.pointerId,
          x: e.clientX,
          y: e.clientY,
          touch: e.pointerType === 'touch' || e.pointerType === 'pen',
          moved: false,
        };
        window.clearTimeout(holdTimer.current);
        window.clearTimeout(ringTimer.current);
        ringTimer.current = window.setTimeout(() => setHolding(true), RING_DELAY_MS);
        holdTimer.current = window.setTimeout(() => {
          heldRef.current = true;
          land();
        }, HOLD_MS);
      },
      onPointerMove: (e: React.PointerEvent) => {
        const press = pressRef.current;
        if (!press?.touch || press.pointerId !== e.pointerId || press.moved) return;
        if (Math.hypot(e.clientX - press.x, e.clientY - press.y) > TAP_SLOP_PX) {
          press.moved = true;
        }
      },
      onPointerUp: (e: React.PointerEvent) => {
        const press = pressRef.current;
        if (press && press.pointerId === e.pointerId) pressRef.current = null;
        release();
        if (!press?.touch || press.pointerId !== e.pointerId) return;
        // Touch taps can lose their synthetic click inside touch-action:none
        // surfaces and after pointer capture, so commit them on pointerup and
        // swallow the following click to avoid toggling twice.
        suppressClickRef.current = true;
        if (optsRef.current.disabled) return;
        if (heldRef.current) {
          heldRef.current = false;
          return;
        }
        if (!press.moved) tap(e);
      },
      onPointerLeave: release,
      onPointerCancel: (e: React.PointerEvent) => {
        const press = pressRef.current;
        if (press && press.pointerId === e.pointerId) {
          pressRef.current = null;
          if (press.touch) {
            suppressClickRef.current = true;
            heldRef.current = false;
          }
        }
        release();
      },
      onClick: (e: React.MouseEvent) => {
        if (optsRef.current.stopPropagation) e.stopPropagation();
        if (suppressClickRef.current) {
          suppressClickRef.current = false;
          return;
        }
        release();
        if (optsRef.current.disabled) return;
        if (heldRef.current) {
          heldRef.current = false;
          e.stopPropagation();
          return;
        }
        tap(e);
      },
    }),
    [land, release, tap],
  );

  return { holding, burst, bursting, handlers };
}
