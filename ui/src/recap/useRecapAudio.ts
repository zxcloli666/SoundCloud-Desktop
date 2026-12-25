import { useCallback, useEffect, useRef, useState } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import type { PlaybackQuality, Track } from '../core/gen/rpc';
import * as store from '../core/store';

function cachedStorageQuality(urn: string): PlaybackQuality | null {
  const track = store.get(`track:${urn}`) as Track | undefined;
  const stored = track?._scd_meta?.storage_quality;
  return stored === 'sq' || stored === 'hq' || stored === 'uq' ? stored : null;
}

export type PreviewTarget = {
  urn: string;
  title?: string | null;
  artistName?: string | null;
  artworkUrl?: string | null;
  startMs?: number | null;
  lengthMs?: number | null;
  durationMs?: number | null;
};

export function useRecapAudio(
  muted: boolean,
  paused: boolean,
  autoTarget: PreviewTarget | null,
  contextKey: string,
) {
  const visible = usePageVisible();
  const previewActive = useSlice(
    'player.preview',
    (p) => p?.kind === 'moment' && p.phase === 'playing',
  );
  const activeKeyRef = useRef<string | null>(null);
  const manualRef = useRef<boolean>(false);
  const manualStoppedRef = useRef<boolean>(false);
  const prevContextRef = useRef<string>(contextKey);
  const loopTimerRef = useRef<number | null>(null);
  const [activeTrack, setActiveTrack] = useState<PreviewTarget | null>(null);
  const [playingKey, setPlayingKey] = useState<string | null>(null);

  const clearLoop = useCallback(() => {
    if (loopTimerRef.current !== null) {
      window.clearTimeout(loopTimerRef.current);
      loopTimerRef.current = null;
    }
  }, []);

  const stopPreview = useCallback(
    (fadeMs = 240) => {
      clearLoop();
      activeKeyRef.current = null;
      manualRef.current = false;
      setPlayingKey(null);
      void rpc('preview.stop', { fade_ms: fadeMs, kind: 'moment' }).catch(() => {});
    },
    [clearLoop],
  );

  const startPlayback = useCallback(
    (target: PreviewTarget, isManual: boolean) => {
      clearLoop();
      const startMs = Math.max(0, Math.round(target.startMs ?? 0));
      const lengthMs = target.lengthMs && target.lengthMs > 0 ? target.lengthMs : 20_000;
      const endMs = startMs + lengthMs;
      const key = `${target.urn}:${startMs}:${endMs}`;
      activeKeyRef.current = key;
      manualRef.current = isManual;
      manualStoppedRef.current = false;
      setActiveTrack(target);
      setPlayingKey(key);
      void rpc('preview.play', {
        urn: target.urn,
        kind: 'moment',
        start_ms: startMs,
        end_ms: endMs,
        fade_in_ms: 380,
        crossfade_ms: 380,
        duration_ms: target.durationMs ?? null,
        storage_quality: cachedStorageQuality(target.urn),
        quality: null,
      }).catch(() => {});

      const loopDelay = Math.max(4_000, lengthMs - 650);
      loopTimerRef.current = window.setTimeout(() => {
        if (activeKeyRef.current === key) {
          startPlayback(target, isManual);
        }
      }, loopDelay);
    },
    [clearLoop],
  );

  const playTarget = useCallback(
    (target: PreviewTarget, isManual = true) => {
      const startMs = Math.max(0, Math.round(target.startMs ?? 0));
      const lengthMs = target.lengthMs && target.lengthMs > 0 ? target.lengthMs : 20_000;
      const key = `${target.urn}:${startMs}:${startMs + lengthMs}`;
      if (isManual && activeKeyRef.current === key) {
        manualStoppedRef.current = true;
        stopPreview(180);
        return;
      }
      startPlayback(target, isManual);
    },
    [startPlayback, stopPreview],
  );

  useEffect(() => {
    const contextChanged = prevContextRef.current !== contextKey;
    prevContextRef.current = contextKey;
    if (contextChanged) {
      manualRef.current = false;
      manualStoppedRef.current = false;
    }

    if (!visible || muted || paused) {
      if (activeKeyRef.current) stopPreview(180);
      if (autoTarget && !manualRef.current) setActiveTrack(autoTarget);
      if (!autoTarget && contextChanged) setActiveTrack(null);
      return;
    }
    if (!autoTarget) {
      if (!manualRef.current) {
        if (activeKeyRef.current) stopPreview(220);
        setActiveTrack(null);
      }
      return;
    }
    if (!contextChanged && (manualRef.current || manualStoppedRef.current)) return;
    const startMs = Math.max(0, Math.round(autoTarget.startMs ?? 0));
    const lengthMs = autoTarget.lengthMs && autoTarget.lengthMs > 0 ? autoTarget.lengthMs : 20_000;
    const key = `${autoTarget.urn}:${startMs}:${startMs + lengthMs}`;
    setActiveTrack(autoTarget);
    if (activeKeyRef.current === key) return;
    startPlayback(autoTarget, false);
  }, [autoTarget, contextKey, muted, paused, startPlayback, stopPreview, visible]);

  useEffect(() => {
    return () => {
      clearLoop();
      void rpc('preview.stop', { fade_ms: 180, kind: 'moment' }).catch(() => {});
    };
  }, [clearLoop]);

  const isPlaying = Boolean(
    activeTrack && !muted && !paused && visible && (previewActive || playingKey !== null),
  );

  return { activeTrack, isPlaying, playTarget, stopPreview };
}
