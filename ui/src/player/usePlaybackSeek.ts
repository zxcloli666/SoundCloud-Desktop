import { useCallback, useEffect, useMemo, useState } from 'react';
import { rpc, useConnectionStatus, usePageVisible, useSlice } from '../core';
import type { AbLoop } from '../core/gen/rpc';

type Waveform = { urn: string; count: number; bars: number[] };
const cache = new Map<84 | 96, Waveform>();

type SeekTrack = {
  urn: string | null;
  isLocal: boolean;
  durationSec: number;
};

type SeekPlayback = {
  playing: boolean;
  abLoop: AbLoop | null;
};

function sameSeekTrack(a: SeekTrack, b: SeekTrack): boolean {
  return a.urn === b.urn && a.isLocal === b.isLocal && a.durationSec === b.durationSec;
}

function sameAb(a: AbLoop | null, b: AbLoop | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.a === b.a && (a.b ?? null) === (b.b ?? null);
}

function samePlayback(a: SeekPlayback, b: SeekPlayback): boolean {
  return a.playing === b.playing && sameAb(a.abLoop, b.abLoop);
}

function fallbackBars(seedText: string, count: number): number[] {
  let seed = 2166136261;
  for (let i = 0; i < seedText.length; i += 1) {
    seed ^= seedText.charCodeAt(i);
    seed = Math.imul(seed, 16777619);
  }
  const bars: number[] = [];
  for (let i = 0; i < count; i += 1) {
    seed = Math.imul(seed ^ (seed >>> 15), 2246822519);
    const wave = Math.sin((i / count) * Math.PI);
    const jitter = ((seed >>> 0) % 1000) / 1000;
    bars.push((count === 84 ? 0.18 : 0.16) + wave * 0.44 + jitter * (count === 84 ? 0.34 : 0.36));
  }
  return bars;
}

export function usePlaybackSeek(count: 84 | 96, enabled = true) {
  const connection = useConnectionStatus();
  const track = useSlice(
    'ui.player_track',
    (v): SeekTrack => ({
      urn: v?.urn ?? null,
      isLocal: v?.is_local ?? false,
      durationSec: v && v.duration_ms > 0 ? v.duration_ms / 1000 : 0,
    }),
    sameSeekTrack,
  );
  const playback = useSlice(
    'player.now',
    (now): SeekPlayback => ({
      playing: now?.playing ?? false,
      abLoop: now?.ab_loop ?? null,
    }),
    samePlayback,
  );

  const visible = usePageVisible();
  const { urn, isLocal } = track;
  const [loaded, setLoaded] = useState(() => cache.get(count));
  const fallback = useMemo(() => (urn ? fallbackBars(urn, count) : undefined), [urn, count]);

  useEffect(() => {
    if (!enabled || !visible || !urn || isLocal) return;
    const cached = cache.get(count);
    if (cached?.urn === urn) {
      setLoaded(cached);
      return;
    }
    let alive = true;
    void rpc('waveform.bars', { urn, count })
      .then((res) => {
        if (!alive || !res?.bars.length) return;
        const entry = { urn, count, bars: res.bars };
        cache.set(count, entry);
        setLoaded(entry);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [urn, count, enabled, visible, isLocal]);

  const bars = !isLocal && loaded?.count === count && loaded.urn === urn ? loaded.bars : fallback;
  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);

  const disconnected = connection === 'disconnected';

  return { track, playback, bars, onSeek, disconnected };
}
