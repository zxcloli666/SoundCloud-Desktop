import { useCallback, useEffect, useRef, useState } from 'react';

const ART_SETTLE_MS = 240;
const ART_SETTLE_FALLBACK_MS = 1200;

export type ArtSettle = {
  id: number;
  swipe: 'next' | 'prev';
  dx: number;
  width: number;
  ratio: number;
  outgoingCover: string | null;
  incomingCover: string | null;
  outgoingUrn: string | null;
  moved: boolean;
  animDone: boolean;
  dataReady: boolean;
};

export type StartArtSettle = {
  swipe: 'next' | 'prev';
  dx: number;
  width: number;
  ratio: number;
  outgoingCover: string | null;
  incomingCover: string | null;
  outgoingUrn: string | null;
};

export function useArtworkSettle(currentUrn: string | null) {
  const [settle, setSettle] = useState<ArtSettle | null>(null);
  const idRef = useRef(0);

  const startSettle = useCallback((input: StartArtSettle) => {
    const id = idRef.current + 1;
    idRef.current = id;
    setSettle({ ...input, id, moved: false, animDone: false, dataReady: false });
  }, []);

  const clearSettle = useCallback(() => {
    setSettle(null);
  }, []);

  const activeId = settle?.id;
  useEffect(() => {
    const id = activeId;
    if (id === undefined) return;
    const raf = requestAnimationFrame(() => {
      setSettle((prev) => (prev && prev.id === id ? { ...prev, moved: true } : prev));
    });
    const animTimer = window.setTimeout(() => {
      setSettle((prev) => (prev && prev.id === id ? { ...prev, animDone: true } : prev));
    }, ART_SETTLE_MS);
    const fallbackTimer = window.setTimeout(() => {
      setSettle((prev) =>
        prev && prev.id === id ? { ...prev, animDone: true, dataReady: true } : prev,
      );
    }, ART_SETTLE_FALLBACK_MS);
    return () => {
      cancelAnimationFrame(raf);
      window.clearTimeout(animTimer);
      window.clearTimeout(fallbackTimer);
    };
  }, [activeId]);

  useEffect(() => {
    if (!settle || settle.dataReady) return;
    if (currentUrn !== settle.outgoingUrn) {
      setSettle((prev) => (prev && prev.id === settle.id ? { ...prev, dataReady: true } : prev));
    }
  }, [currentUrn, settle]);

  useEffect(() => {
    if (!settle?.animDone || !settle.dataReady) return;
    setSettle(null);
  }, [settle]);

  return { settle, startSettle, clearSettle };
}

export function artSettleStyles(settle: ArtSettle | null) {
  if (!settle) {
    return {
      outTransform: undefined,
      outOpacity: 1,
      inTransform: undefined,
      inOpacity: 1,
    } as const;
  }
  const side = settle.swipe === 'next' ? 1 : -1;
  return {
    outTransform: settle.moved
      ? `translate3d(${-side * (settle.width + 64)}px, 0, 0) scale(0.7)`
      : `translate3d(${settle.dx}px, 0, 0) scale(${1 - 0.18 * settle.ratio})`,
    outOpacity: settle.moved ? 0.15 : 1 - 0.12 * settle.ratio,
    inTransform: settle.moved
      ? 'translate3d(0, 0, 0) scale(1)'
      : `translate3d(${settle.dx + side * (settle.width + 16)}px, 0, 0) scale(${0.68 + 0.32 * settle.ratio})`,
    inOpacity: settle.moved ? 1 : Math.min(1, settle.ratio * 1.35),
  };
}
