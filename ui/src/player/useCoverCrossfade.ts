import { useEffect, useRef, useState } from 'react';

const CROSSFADE_HOLD_MS = 460;

export function useCoverCrossfade(cover: string | null, holdMs = CROSSFADE_HOLD_MS) {
  const [frames, setFrames] = useState<{ current: string | null; previous: string | null }>(() => ({
    current: cover,
    previous: null,
  }));
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    setFrames((prev) => {
      if (prev.current === cover) return prev;
      return { current: cover, previous: prev.current };
    });
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    timerRef.current = window.setTimeout(() => {
      timerRef.current = null;
      setFrames((prev) => (prev.previous ? { ...prev, previous: null } : prev));
    }, holdMs);
  }, [cover, holdMs]);

  useEffect(
    () => () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    },
    [],
  );

  return frames;
}
