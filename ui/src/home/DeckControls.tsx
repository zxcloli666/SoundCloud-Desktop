import { type MouseEventHandler, memo, useCallback, useEffect, useMemo, useRef } from 'react';
import { rpc, useConnectionStatus, usePageVisible, useSlice } from '../core';
import type { AbLoop } from '../core/gen/rpc';
import { useT } from '../i18n';
import { PlayerTransportRow, PlayerZone } from '../player/PlayerZones';
import { Seek } from '../ui';
import './DeckControls.css';

const DECK_BARS = 84;
const WAVEFORM_CACHE_MAX = 64;
const waveformCache = new Map<string, number[]>();

function cacheWaveform(urn: string, bars: number[]) {
  waveformCache.set(urn, bars);
  if (waveformCache.size > WAVEFORM_CACHE_MAX) {
    const oldest = waveformCache.keys().next().value;
    if (oldest) waveformCache.delete(oldest);
  }
}

function paintWaveform(container: HTMLDivElement | null, bars: ReadonlyArray<number>) {
  if (!container) return;
  const nodes = container.querySelectorAll<HTMLElement>('.ui-seek__bar');
  const len = Math.min(nodes.length, bars.length);
  for (let i = 0; i < len; i += 1) {
    const h = bars[i] ?? 0.14;
    const pct = Math.max(12, Math.min(100, Math.round(h * 100)));
    const node = nodes[i];
    if (node) node.style.height = `${pct}%`;
  }
}

type SeekTrack = {
  urn: string | null;
  isLocal: boolean;
  durationSec: number;
};

type SeekPlayback = {
  playing: boolean;
  abLoop: AbLoop | null;
};

function sameTrack(a: SeekTrack, b: SeekTrack): boolean {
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

function fallbackBars(seedText: string): number[] {
  let seed = 2166136261;
  for (let i = 0; i < seedText.length; i += 1) {
    seed ^= seedText.charCodeAt(i);
    seed = Math.imul(seed, 16777619);
  }
  const bars: number[] = [];
  for (let i = 0; i < DECK_BARS; i += 1) {
    seed = Math.imul(seed ^ (seed >>> 15), 2246822519);
    const wave = Math.sin((i / DECK_BARS) * Math.PI);
    const jitter = ((seed >>> 0) % 1000) / 1000;
    bars.push(0.18 + wave * 0.44 + jitter * 0.34);
  }
  return bars;
}

export const DeckSeek = memo(function DeckSeek() {
  const t = useT();
  const connection = useConnectionStatus();
  const track = useSlice(
    'ui.player_track',
    (v): SeekTrack => ({
      urn: v?.urn ?? null,
      isLocal: v?.is_local ?? false,
      durationSec: v && v.duration_ms > 0 ? v.duration_ms / 1000 : 0,
    }),
    sameTrack,
  );
  const playback = useSlice(
    'player.now',
    (n): SeekPlayback => ({
      playing: n?.playing ?? false,
      abLoop: n?.ab_loop ?? null,
    }),
    samePlayback,
  );
  const visible = usePageVisible();
  const barsRef = useRef<HTMLDivElement | null>(null);
  const loadedUrnRef = useRef<string | null>(null);
  const fallback = useMemo(() => (track.urn ? fallbackBars(track.urn) : undefined), [track.urn]);

  useEffect(() => {
    const urn = track.urn;
    if (!visible || !urn || track.isLocal || loadedUrnRef.current === urn) return;
    const cached = waveformCache.get(urn);
    if (cached) {
      loadedUrnRef.current = urn;
      paintWaveform(barsRef.current, cached);
      return;
    }
    let alive = true;
    void rpc('waveform.bars', { urn, count: DECK_BARS })
      .then((res) => {
        if (!alive || !res || res.bars.length === 0) return;
        loadedUrnRef.current = urn;
        cacheWaveform(urn, res.bars);
        paintWaveform(barsRef.current, res.bars);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [track.urn, track.isLocal, visible]);

  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);
  const disconnected = connection === 'disconnected';

  return (
    <div data-ui="deck-seek" className="dk-seek">
      <Seek
        variant="waveform"
        bars={fallback}
        barsRef={barsRef}
        liveClock
        playing={playback.playing}
        durationSec={track.durationSec}
        disabled={disconnected || !track.urn}
        disconnected={disconnected}
        abLoop={playback.abLoop}
        showTimes
        timesLayout="overlay"
        dataUi="deck-seek-bar"
        ariaLabel={t('seek')}
        onSeek={onSeek}
        className="dk-seek__capsule"
      />
    </div>
  );
});

export const DeckControls = memo(function DeckControls({
  onContextMenu,
}: {
  onContextMenu?: MouseEventHandler;
}) {
  return (
    <div
      data-ui="deck-controls"
      data-fit="tray"
      className="deck-round dk-controls"
      onContextMenu={onContextMenu}
    >
      <div className="dk-controls__seek">
        <DeckSeek />
      </div>
      <div className="dk-controls__transport">
        <PlayerTransportRow surface="deck" />
      </div>
      <div data-ui="deck-tray" className="dk-controls__tray">
        <PlayerZone surface="deck" zone="left" className="dk-controls__group" />
        <PlayerZone surface="deck" zone="right" className="dk-controls__group" />
      </div>
    </div>
  );
});
