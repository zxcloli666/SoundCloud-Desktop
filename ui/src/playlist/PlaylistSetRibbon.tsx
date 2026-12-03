import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerClock } from '../core/gen/rpc';
import * as socket from '../core/socket';
import * as store from '../core/store';
import { useT } from '../i18n';
import { extrapolatePosition } from '../ui';
import './PlaylistSetRibbon.css';

export const PlaylistSetRibbon = memo(function PlaylistSetRibbon() {
  const t = useT();
  const ribbon = useSlice('ui.playlist_ribbon', (s) => s);
  const [hovered, setHovered] = useState<number | null>(null);
  const fillRef = useRef<HTMLDivElement | null>(null);

  const bars = ribbon?.bars ?? [];
  const totalTracks = ribbon?.totalTracks ?? 0;
  const playing = ribbon?.playing ?? false;
  const isHere = playing || (ribbon?.paused ?? false);
  const activeIndex = isHere && ribbon?.activeIndex != null ? ribbon.activeIndex : -1;

  const activeBarIdx =
    activeIndex >= 0 && bars.length > 0 && totalTracks > 0
      ? Math.min(bars.length - 1, Math.floor((activeIndex / totalTracks) * bars.length))
      : -1;

  useEffect(() => {
    const fill = fillRef.current;
    if (!fill) return;
    if (!isHere || activeBarIdx < 0 || bars.length === 0) {
      fill.style.width = '0%';
      return;
    }

    const paint = () => {
      const clock = store.get('player.clock') as PlayerClock | undefined;
      const deck = store.get('player.deck') as { duration?: number } | undefined;
      const dur = deck?.duration ?? 0;
      const pos = extrapolatePosition(clock, dur, performance.now());
      const intra = dur > 0 ? Math.max(0, Math.min(1, pos / dur)) : 0;
      const pct = ((activeBarIdx + intra) / bars.length) * 100;
      fill.style.width = `${Math.max(0, Math.min(100, pct)).toFixed(2)}%`;
    };

    const unsub = socket.hold('player.clock');
    const unlisten = store.listen('player.clock', paint);
    paint();

    let raf = 0;
    const tick = () => {
      paint();
      raf = requestAnimationFrame(tick);
    };
    if (playing) raf = requestAnimationFrame(tick);

    return () => {
      if (raf) cancelAnimationFrame(raf);
      unlisten();
      unsub();
    };
  }, [isHere, playing, activeBarIdx, bars.length]);

  if (!ribbon || bars.length < 2) return null;

  const hoverBar = hovered != null ? bars[hovered] : null;

  return (
    <div className="pl-ribbon" data-ui="set-ribbon">
      <div className="pl-ribbon__head">
        <span className="pl-ribbon__label">{t('plTheSet')}</span>
        <span className="pl-ribbon__hint">
          {hoverBar
            ? `#${hoverBar.index + 1} · ${hoverBar.title}`
            : activeBarIdx >= 0 && bars[activeBarIdx]
              ? `#${activeIndex + 1} / ${totalTracks}`
              : t('plTracksCount', { count: totalTracks })}
        </span>
      </div>
      <div className="pl-ribbon__stage" onMouseLeave={() => setHovered(null)}>
        <div ref={fillRef} className="pl-ribbon__progress" aria-hidden="true" />
        <div className="pl-ribbon__bars">
          {bars.map((bar, i) => {
            const passed = activeBarIdx >= 0 && i < activeBarIdx;
            const current = i === activeBarIdx;
            return (
              <button
                key={i}
                type="button"
                aria-label={`${bar.index + 1}. ${bar.title}`}
                className={['pl-ribbon__bar', passed && 'is-passed', current && 'is-current']
                  .filter(Boolean)
                  .join(' ')}
                onMouseEnter={() => setHovered(i)}
                onClick={() =>
                  void rpc('ui.playlist_play_track', { index: bar.index }).catch(() => {})
                }
              >
                <span
                  className="pl-ribbon__stick"
                  style={{
                    height: `${Math.round(bar.height * 100)}%`,
                    background: current ? 'var(--color-accent)' : bar.color,
                  }}
                />
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
});
