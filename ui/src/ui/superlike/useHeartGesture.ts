import type React from 'react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { subscribeVisibility } from '../../core';

export const HOLD_MS = 500;
const RING_DELAY_MS = 140;
export const RING_FILL_MS = HOLD_MS - RING_DELAY_MS;
const BURST_MS = 700;

export interface HeartGesture {
  holding: boolean;
  burst: number;
  bursting: boolean;
  handlers: {
    onPointerDown: (e: React.PointerEvent) => void;
    onPointerUp: () => void;
    onPointerLeave: () => void;
    onPointerCancel: () => void;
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
  onTap?: (e: React.MouseEvent) => void;
  onSuperlike: () => Promise<boolean> | boolean;
}): HeartGesture {
  const [holding, setHolding] = useState(false);
  const [burst, setBurst] = useState(0);
  const [bursting, setBursting] = useState(false);
  const holdTimer = useRef<number | undefined>(undefined);
  const ringTimer = useRef<number | undefined>(undefined);
  const burstTimer = useRef<number | undefined>(undefined);
  const heldRef = useRef(false);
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

  const handlers = useMemo(
    () => ({
      onPointerDown: (e: React.PointerEvent) => {
        if (e.button !== 0 || optsRef.current.disabled) return;
        if (optsRef.current.stopPropagation) e.stopPropagation();
        heldRef.current = false;
        window.clearTimeout(holdTimer.current);
        window.clearTimeout(ringTimer.current);
        ringTimer.current = window.setTimeout(() => setHolding(true), RING_DELAY_MS);
        holdTimer.current = window.setTimeout(() => {
          heldRef.current = true;
          land();
        }, HOLD_MS);
      },
      onPointerUp: release,
      onPointerLeave: release,
      onPointerCancel: release,
      onClick: (e: React.MouseEvent) => {
        if (optsRef.current.stopPropagation) e.stopPropagation();
        release();
        if (optsRef.current.disabled) return;
        if (heldRef.current) {
          heldRef.current = false;
          e.stopPropagation();
          return;
        }
        if (optsRef.current.onTap) optsRef.current.onTap(e);
        else land();
      },
    }),
    [land, release],
  );

  return { holding, burst, bursting, handlers };
}
