import { useCallback, useEffect, useRef } from 'react';
import { rpc, usePageVisible } from '../core';

export type PreviewTarget = {
  urn: string;
  startMs?: number | null;
  lengthMs?: number | null;
  durationMs?: number | null;
};

export function useRecapAudio(muted: boolean, autoTarget: PreviewTarget | null) {
  const visible = usePageVisible();
  const activeKeyRef = useRef<string | null>(null);
  const manualRef = useRef<boolean>(false);

  const stopPreview = useCallback((fadeMs = 240) => {
    activeKeyRef.current = null;
    manualRef.current = false;
    void rpc('preview.stop', { fadeMs, kind: 'moment' }).catch(() => {});
  }, []);

  const playTarget = useCallback(
    (target: PreviewTarget, isManual = true) => {
      const startMs = Math.max(0, Math.round(target.startMs ?? 0));
      const lengthMs = target.lengthMs && target.lengthMs > 0 ? target.lengthMs : 20_000;
      const endMs = startMs + lengthMs;
      const key = `${target.urn}:${startMs}:${endMs}`;
      if (isManual && activeKeyRef.current === key) {
        stopPreview(180);
        return;
      }
      activeKeyRef.current = key;
      manualRef.current = isManual;
      void rpc('preview.play', {
        urn: target.urn,
        kind: 'moment',
        startMs,
        endMs,
        fadeInMs: 420,
        crossfadeMs: 420,
        durationMs: target.durationMs ?? null,
        storageQuality: null,
        quality: null,
      }).catch(() => {});
    },
    [stopPreview],
  );

  useEffect(() => {
    if (!visible || muted) {
      if (activeKeyRef.current) stopPreview(180);
      return;
    }
    if (!autoTarget) {
      if (!manualRef.current && activeKeyRef.current) stopPreview(220);
      return;
    }
    const startMs = Math.max(0, Math.round(autoTarget.startMs ?? 0));
    const lengthMs = autoTarget.lengthMs && autoTarget.lengthMs > 0 ? autoTarget.lengthMs : 20_000;
    const key = `${autoTarget.urn}:${startMs}:${startMs + lengthMs}`;
    if (activeKeyRef.current === key) return;
    playTarget(autoTarget, false);
  }, [autoTarget, muted, playTarget, stopPreview, visible]);

  useEffect(() => {
    return () => {
      void rpc('preview.stop', { fadeMs: 180, kind: 'moment' }).catch(() => {});
    };
  }, []);

  return { playTarget, stopPreview };
}
