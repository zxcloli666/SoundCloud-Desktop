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

  useEffect(() => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    if (!cover) {
      // Track metadata may arrive a moment after the new urn. Keep the old
      // blurred cover on screen instead of flashing the black player base.
      if (currentRef.current === null) return;
      timerRef.current = window.setTimeout(() => {
        setFrames((prev) => (prev.current ? { current: null, previous: prev.current } : prev));
        timerRef.current = window.setTimeout(() => {
          timerRef.current = null;
          setFrames((prev) => (prev.previous ? { ...prev, previous: null } : prev));
        }, holdMs);
      }, MISSING_GRACE_MS);
      return () => {
        if (timerRef.current !== null) {
          window.clearTimeout(timerRef.current);
          timerRef.current = null;
        }
      };
    }
    setFrames((prev) => {
      if (prev.current === cover) {
        return prev.previous ? { ...prev, previous: null } : prev;
      }
      return { current: cover, previous: prev.current };
    });
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      setFrames((prev) => (prev.previous ? { ...prev, previous: null } : prev));
    }, holdMs);
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
        timerRef.current = null;
      }
    };
  }, [cover, holdMs]);

  return frames;
}
