import { useCallback, useEffect, useRef, useState } from 'react';

const ART_SETTLE_MS = 260;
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
    let second = 0;
    const first = requestAnimationFrame(() => {
      // Let the browser paint the first settle frame at the release position
      // before moving to the final transform, otherwise the transition has no
      // starting style and the card snaps abruptly.
      second = requestAnimationFrame(() => {
        setSettle((prev) => (prev && prev.id === id ? { ...prev, moved: true } : prev));
      });
    });
    return () => {
      cancelAnimationFrame(first);
      if (second !== 0) cancelAnimationFrame(second);
    };
  }, [activeId]);

  // Start the finish clock only after the browser has actually painted the
  // "moved" frame. A timer started before that can clear the settle frames while
  // the CSS transition is still running (a visible blink on slow frames).
  const movedId = settle?.moved ? settle.id : undefined;
  const animDone = settle?.animDone ?? true;
  useEffect(() => {
    if (movedId === undefined || animDone) return;
    const id = movedId;
    const timer = window.setTimeout(() => {
      setSettle((prev) => (prev && prev.id === id ? { ...prev, animDone: true } : prev));
    }, ART_SETTLE_MS);
    return () => window.clearTimeout(timer);
  }, [movedId, animDone]);

  const fallbackId = settle && !settle.dataReady ? settle.id : undefined;
  useEffect(() => {
    if (fallbackId === undefined) return;
    const id = fallbackId;
    const timer = window.setTimeout(() => {
      setSettle((prev) =>
        prev && prev.id === id ? { ...prev, animDone: true, dataReady: true } : prev,
      );
    }, ART_SETTLE_FALLBACK_MS);
    return () => window.clearTimeout(timer);
  }, [fallbackId]);

  const settleId = settle?.id;
  const settleUrn = settle?.outgoingUrn;
  const waitingForUrn = settle ? !settle.dataReady : false;
  useEffect(() => {
    if (settleId === undefined || !waitingForUrn) return;
    if (currentUrn !== settleUrn) {
      setSettle((prev) => (prev && prev.id === settleId ? { ...prev, dataReady: true } : prev));
    }
  }, [currentUrn, settleId, settleUrn, waitingForUrn]);

  const ready = Boolean(settle?.animDone && settle?.dataReady);
  useEffect(() => {
    if (!ready) return;
    setSettle(null);
  }, [ready]);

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
