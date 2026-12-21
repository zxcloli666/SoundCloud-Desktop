import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useConnectionStatus, usePageVisible, useSlice } from '../core';
import type { AbLoop } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Seek } from '../ui';

const BAR_COUNT = 96;

let cachedBars: { urn: string; bars: number[] } | null = null;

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

function fallbackBars(seedText: string): number[] {
  let seed = 2166136261;
  for (let i = 0; i < seedText.length; i += 1) {
    seed ^= seedText.charCodeAt(i);
    seed = Math.imul(seed, 16777619);
  }
  const bars: number[] = [];
  for (let i = 0; i < BAR_COUNT; i += 1) {
    seed = Math.imul(seed ^ (seed >>> 15), 2246822519);
    const wave = Math.sin((i / BAR_COUNT) * Math.PI);
    const jitter = ((seed >>> 0) % 1000) / 1000;
    bars.push(0.16 + wave * 0.44 + jitter * 0.36);
  }
  return bars;
}

export const PlayerSeek = memo(function PlayerSeek() {
  const t = useT();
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

  const seekStyle = useSlice('settings.desktop', (s) => s?.player_seek_style ?? 'waveform');
  const visible = usePageVisible();
  const [loaded, setLoaded] = useState<{ urn: string; bars: number[] } | null>(() =>
    track.urn && cachedBars?.urn === track.urn ? cachedBars : null,
  );
  const loadedUrnRef = useRef<string | null>(
    track.urn && cachedBars?.urn === track.urn ? track.urn : null,
  );

  useEffect(() => {
    const urn = track.urn;
    if (seekStyle === 'bar' || !visible || !urn || track.isLocal || loadedUrnRef.current === urn) {
      return;
    }
    if (cachedBars?.urn === urn) {
      loadedUrnRef.current = urn;
      setLoaded(cachedBars);
      return;
    }
    let alive = true;
    void rpc('waveform.bars', { urn, count: BAR_COUNT })
      .then((res) => {
        if (alive && res && res.bars.length > 0) {
          cachedBars = { urn, bars: res.bars };
          loadedUrnRef.current = urn;
          setLoaded(cachedBars);
        }
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [track.urn, track.isLocal, visible, seekStyle]);

  const fallback = useMemo(() => (track.urn ? fallbackBars(track.urn) : undefined), [track.urn]);
  const bars = track.urn && loaded?.urn === track.urn ? loaded.bars : fallback;

  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);

  const disconnected = connection === 'disconnected';

  if (!track.urn) {
    return (
      <Seek
        variant={seekStyle}
        durationSec={0}
        disabled
        disconnected={disconnected}
        showTimes
        timesLayout="inline"
        dataUi="player-seek"
        ariaLabel={t('seek')}
        onSeek={onSeek}
      />
    );
  }

  return (
    <Seek
      variant={seekStyle}
      bars={seekStyle === 'waveform' ? bars : undefined}
      liveClock
      playing={playback.playing}
      durationSec={track.durationSec}
      disabled={disconnected}
      disconnected={disconnected}
      abLoop={playback.abLoop}
      showTimes
      timesLayout="inline"
      toggleRemaining
      dataUi="player-seek"
      ariaLabel={t('seek')}
      onSeek={onSeek}
    />
  );
});
