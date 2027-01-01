import { useCallback, useEffect, useMemo, useRef } from 'react';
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

function paintBarHeights(container: HTMLDivElement | null, bars: ReadonlyArray<number>) {
  if (!container) return;
  const nodes = container.querySelectorAll<HTMLElement>('.ui-seek__bar');
  const len = Math.min(nodes.length, bars.length);
  for (let i = 0; i < len; i += 1) {
    const h = bars[i] ?? 0.14;
    const pct = Math.max(12, Math.min(100, Math.round(h * 100)));
    const node = nodes[i];
    if (node) node.style.transform = `scaleY(${pct / 100})`;
  }
}

export function usePlaybackSeek(count: 84 | 96, enabled = true, paused = false) {
  const connection = useConnectionStatus();
  const track = useSlice(
    'ui.player_track',
    (v): SeekTrack => ({
      urn: v?.urn ?? null,
      isLocal: v?.is_local ?? false,
      durationSec: v && v.duration_ms > 0 ? v.duration_ms / 1000 : 0,
    }),
    (a, b) => paused || sameSeekTrack(a, b),
  );
  const playback = useSlice(
    'player.now',
    (now): SeekPlayback => ({
      playing: now?.playing ?? false,
      abLoop: now?.ab_loop ?? null,
    }),
    (a, b) => paused || samePlayback(a, b),
  );

  const visible = usePageVisible();
  const barsRef = useRef<HTMLDivElement | null>(null);
  const { urn, isLocal } = track;
  const bars = useMemo(() => {
    if (!urn) return undefined;
    const cached = cache.get(count);
    if (!isLocal && cached?.urn === urn) return cached.bars;
    return fallbackBars(urn, count);
  }, [urn, isLocal, count]);

  useEffect(() => {
    if (paused || !enabled || !visible || !urn || isLocal) return;
    const cached = cache.get(count);
    if (cached?.urn === urn) {
      paintBarHeights(barsRef.current, cached.bars);
      return;
    }
    let alive = true;
    void rpc('waveform.bars', { urn, count })
      .then((res) => {
        if (!alive || !res?.bars.length) return;
        const entry = { urn, count, bars: res.bars };
        cache.set(count, entry);
        paintBarHeights(barsRef.current, res.bars);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [urn, count, enabled, paused, visible, isLocal]);

  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);

  const disconnected = connection === 'disconnected';

  return { track, playback, bars, barsRef, onSeek, disconnected };
}
