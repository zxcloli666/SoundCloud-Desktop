import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useConnectionStatus, usePageVisible, useSlice } from '../core';
import type { AbLoop } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Seek } from '../ui';
import './DeckSeek.css';

const BAR_COUNT = 52;
const LOCAL_PREFIX = 'local:track:';

type SeekMeta = {
  track: string | null;
  abLoop: AbLoop | null;
};

function sameAb(a: AbLoop | null, b: AbLoop | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.a === b.a && (a.b ?? null) === (b.b ?? null);
}

function sameMeta(a: SeekMeta, b: SeekMeta): boolean {
  return a.track === b.track && sameAb(a.abLoop, b.abLoop);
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
    bars.push(0.18 + wave * 0.42 + jitter * 0.35);
  }
  return bars;
}

const DeckSeekWithTrack = memo(function DeckSeekWithTrack({
  urn,
  abLoop,
  disconnected,
}: {
  urn: string;
  abLoop: AbLoop | null;
  disconnected: boolean;
}) {
  const t = useT();
  const isLocal = urn.startsWith(LOCAL_PREFIX);
  const clock = useSlice('player.clock', (c) => c);
  const deckDuration = useSlice('player.deck', (d) => d?.duration ?? null);
  const loading = useSlice('player.deck', (d) => d?.loading ?? false);
  const trackDurationMs = useSlice(`track:${urn}`, (v) => v?.duration ?? 0);
  const localDurationMs = useSlice(
    `local_track:${urn}`,
    (v) => v?.durationMs ?? v?.track.duration ?? 0,
  );
  const visible = usePageVisible();
  const [bars, setBars] = useState<number[]>(() => fallbackBars(urn));
  const loadedUrnRef = useRef<string | null>(null);

  useEffect(() => {
    if (loadedUrnRef.current !== urn) {
      setBars(fallbackBars(urn));
    }
    if (!visible || isLocal || loadedUrnRef.current === urn) return;
    let alive = true;
    void rpc('waveform.bars', { urn, count: BAR_COUNT })
      .then((res) => {
        if (alive && res && res.bars.length > 0) {
          loadedUrnRef.current = urn;
          setBars(res.bars);
        }
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [urn, isLocal, visible]);

  const fallbackSec = (trackDurationMs || localDurationMs) / 1000;
  const durationSec = deckDuration ?? fallbackSec;

  const onSeek = useCallback((pos: number) => {
    void rpc('player.seek', { pos }).catch(() => {});
  }, []);

  return (
    <Seek
      className="dk-wave-bay"
      variant="waveform"
      bars={bars}
      clock={clock}
      durationSec={durationSec}
      loading={loading}
      disabled={disconnected}
      disconnected={disconnected}
      abLoop={abLoop}
      showTimes
      toggleRemaining
      ariaLabel={t('seek')}
      onSeek={onSeek}
    />
  );
});

export const DeckSeek = memo(function DeckSeek() {
  const t = useT();
  const connection = useConnectionStatus();
  const meta = useSlice(
    'player.now',
    (now): SeekMeta => ({
      track: now?.track ?? null,
      abLoop: now?.abLoop ?? null,
    }),
    sameMeta,
  );
  const onSeek = useCallback(() => {}, []);

  const disconnected = connection === 'disconnected';
  if (!meta.track) {
    return (
      <Seek
        className="dk-wave-bay"
        variant="waveform"
        clock={undefined}
        durationSec={0}
        disabled
        disconnected={disconnected}
        showTimes
        ariaLabel={t('seek')}
        onSeek={onSeek}
      />
    );
  }

  return <DeckSeekWithTrack urn={meta.track} abLoop={meta.abLoop} disconnected={disconnected} />;
});
