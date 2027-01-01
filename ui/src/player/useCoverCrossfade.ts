import { useEffect, useRef, useState } from 'react';

const CROSSFADE_HOLD_MS = 460;
const MISSING_GRACE_MS = 1000;

export function useCoverCrossfade(cover: string | null, holdMs = CROSSFADE_HOLD_MS) {
  const [frames, setFrames] = useState<{ current: string | null; previous: string | null }>(() => ({
    current: cover,
    previous: null,
  }));
  const currentRef = useRef(frames.current);
  currentRef.current = frames.current;
  const timerRef = useRef<number | null>(null);
  const tokenRef = useRef(0);

  useEffect(() => {
    const token = tokenRef.current + 1;
    tokenRef.current = token;
    const clearTimer = () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
    };
    const current = () => tokenRef.current === token;
    clearTimer();

    if (!cover) {
      // Track metadata may arrive a moment after the new urn. Keep the old
      // blurred cover on screen instead of flashing the black player base.
      if (currentRef.current === null) return;
      timerRef.current = window.setTimeout(() => {
        if (!current()) return;
        setFrames((prev) => (prev.current ? { current: null, previous: prev.current } : prev));
        timerRef.current = window.setTimeout(() => {
          timerRef.current = null;
          if (!current()) return;
          setFrames((prev) => (prev.previous ? { ...prev, previous: null } : prev));
        }, holdMs);
      }, MISSING_GRACE_MS);
      return () => {
        clearTimer();
      };
    }

    if (cover === currentRef.current) return;
    let cancelled = false;
    const commit = () => {
      if (cancelled || !current()) return;
      setFrames((prev) => {
        if (prev.current === cover) {
          return prev.previous ? { ...prev, previous: null } : prev;
        }
        return { current: cover, previous: prev.current };
      });
      clearTimer();
      timerRef.current = window.setTimeout(() => {
        timerRef.current = null;
        if (!current()) return;
        setFrames((prev) => (prev.previous ? { ...prev, previous: null } : prev));
      }, holdMs);
    };

    const img = new Image();
    img.decoding = 'async';
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      if (img.complete && img.naturalWidth > 0) commit();
      else if (currentRef.current === null) commit();
    };
    img.onload = finish;
    img.onerror = finish;
    img.src = cover;
    if (typeof img.decode === 'function') {
      void img.decode().then(finish, finish);
    } else if (img.complete) {
      finish();
    }

    return () => {
      cancelled = true;
      img.onload = null;
      img.onerror = null;
      clearTimer();
    };
  }, [cover, holdMs]);

  return frames;
}
