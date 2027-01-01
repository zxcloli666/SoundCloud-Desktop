import { type MouseEvent, memo, useCallback, useEffect, useMemo, useRef } from 'react';
import { useVisibleRaf } from '../../core';
import type { PlayerClock } from '../../core/gen/rpc';
import * as socket from '../../core/socket';
import * as store from '../../core/store';
import { useT } from '../../i18n';
import { extrapolatePosition } from '../../ui';

const BARS = 28;

function seedBars(seed: string): number[] {
  let h = 2166136261;
  for (let i = 0; i < seed.length; i += 1) {
    h ^= seed.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  const out: number[] = [];
  for (let i = 0; i < BARS; i += 1) {
    h ^= h << 13;
    h ^= h >>> 17;
    h ^= h << 5;
    const norm = ((h >>> 0) % 1000) / 1000;
    const envelope = 0.35 + 0.65 * Math.sin(((i + 1) / (BARS + 1)) * Math.PI);
    out.push(Math.round((0.2 + norm * 0.8 * envelope) * 100));
  }
  return out;
}

export const EmbedWave = memo(function EmbedWave({
  urn,
  durationMs,
  active,
  playing,
  onSeekMs,
}: {
  urn: string;
  durationMs: number;
  active: boolean;
  playing: boolean;
  onSeekMs: (ms: number) => void;
}) {
  const t = useT();
  const bars = useMemo(() => seedBars(urn), [urn]);
  const fillRef = useRef<HTMLDivElement | null>(null);
  const trackRef = useRef<HTMLDivElement | null>(null);

  const paint = useCallback(() => {
    const el = fillRef.current;
    if (!el) return;
    if (!active || durationMs <= 0) {
      el.style.clipPath = 'inset(0 100% 0 0)';
      return;
    }
    const clock = store.get('player.clock') as PlayerClock | undefined;
    const posSec = extrapolatePosition(clock, 0);
    const pct = Math.max(0, Math.min(1, (posSec * 1000) / durationMs));
    el.style.clipPath = `inset(0 ${((1 - pct) * 100).toFixed(2)}% 0 0)`;
  }, [active, durationMs]);

  useEffect(() => {
    if (!active) {
      paint();
      return;
    }
    const release = socket.hold('player.clock');
    const unlisten = store.listen('player.clock', () => {
      if (!playing) paint();
    });
    paint();
    return () => {
      unlisten();
      release();
    };
  }, [paint, active, playing]);

  useVisibleRaf(active && playing, paint);

  const handleClick = (event: MouseEvent<HTMLDivElement>) => {
    if (durationMs <= 0) return;
    const rect = trackRef.current?.getBoundingClientRect();
    if (!rect || rect.width <= 0) return;
    const ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    onSeekMs(Math.round(ratio * durationMs));
  };

  return (
    <div
      ref={trackRef}
      role="slider"
      tabIndex={0}
      aria-label={t('chEmbTrackSeek')}
      aria-valuemin={0}
      aria-valuemax={durationMs}
      aria-valuenow={0}
      onClick={handleClick}
      className="ch-emb__wave"
    >
      <div className="ch-emb__wave-layer ch-emb__wave-bg">
        {bars.map((h, i) => (
          <span key={i} style={{ height: `${h}%` }} />
        ))}
      </div>
      <div
        ref={fillRef}
        className="ch-emb__wave-layer ch-emb__wave-fg"
        style={{ clipPath: 'inset(0 100% 0 0)' }}
      >
        {bars.map((h, i) => (
          <span key={i} style={{ height: `${h}%` }} />
        ))}
      </div>
    </div>
  );
});
