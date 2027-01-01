import { memo, type PointerEvent, useEffect, useRef } from 'react';
import { rpc, startVisibleRaf, useSlice, watchSlice } from '../core';
import type { PlayerClock } from '../core/gen/rpc';
import { useT } from '../i18n';
import { extrapolatePosition, formatTime } from '../ui';

export const HeroProgress = memo(function HeroProgress({ thin = false }: { thin?: boolean }) {
  const t = useT();
  const durationSec = useSlice('ui.player_track', (v) =>
    v && v.duration_ms > 0 ? v.duration_ms / 1000 : 0,
  );
  const fillRef = useRef<HTMLSpanElement | null>(null);
  const nowRef = useRef<HTMLSpanElement | null>(null);
  const totalRef = useRef<HTMLSpanElement | null>(null);
  const clockRef = useRef<PlayerClock | undefined>(undefined);
  const durationRef = useRef(durationSec);
  durationRef.current = durationSec;
  const dragRef = useRef<number | null>(null);

  useEffect(() => {
    let lastNow = '';
    let lastTotal = '';
    const paint = () => {
      const at = dragRef.current ?? extrapolatePosition(clockRef.current, durationSec);
      const ratio = durationSec > 0 ? Math.min(1, Math.max(0, at / durationSec)) : 0;
      if (fillRef.current) fillRef.current.style.transform = `scaleX(${ratio})`;
      const nowText = formatTime(at);
      if (nowRef.current && nowText !== lastNow) {
        lastNow = nowText;
        nowRef.current.textContent = nowText;
      }
      const totalText = formatTime(durationSec);
      if (totalRef.current && totalText !== lastTotal) {
        lastTotal = totalText;
        totalRef.current.textContent = totalText;
      }
    };

    let stopRaf: (() => void) | null = null;
    const syncRaf = () => {
      const active = Boolean(clockRef.current?.playing && dragRef.current === null);
      if (active && !stopRaf) {
        stopRaf = startVisibleRaf(paint);
      } else if (!active && stopRaf) {
        stopRaf();
        stopRaf = null;
      }
    };

    const unwatch = watchSlice('player.clock', (next) => {
      clockRef.current = next;
      paint();
      syncRaf();
    });

    return () => {
      unwatch();
      stopRaf?.();
    };
  }, [durationSec]);

  const timeAt = (event: PointerEvent<HTMLSpanElement>): number => {
    const box = event.currentTarget.getBoundingClientRect();
    const total = durationRef.current;
    if (box.width <= 0 || total <= 0) return 0;
    const ratio = Math.min(1, Math.max(0, (event.clientX - box.left) / box.width));
    return ratio * total;
  };

  const preview = (seconds: number) => {
    dragRef.current = seconds;
    const total = durationRef.current;
    if (fillRef.current && total > 0) {
      fillRef.current.style.transform = `scaleX(${Math.min(1, Math.max(0, seconds / total))})`;
    }
    if (nowRef.current) nowRef.current.textContent = formatTime(seconds);
  };

  const bar = (
    <span
      role="slider"
      tabIndex={-1}
      aria-label={t('qSeek')}
      aria-valuemin={0}
      aria-valuemax={100}
      className={thin ? 'q-seek q-seek--thin' : 'q-seek'}
      data-no-drag=""
      onPointerDown={(event) => {
        if (event.button !== 0 || durationRef.current <= 0) return;
        event.preventDefault();
        event.stopPropagation();
        event.currentTarget.setPointerCapture(event.pointerId);
        preview(timeAt(event));
      }}
      onPointerMove={(event) => {
        if (dragRef.current !== null) preview(timeAt(event));
      }}
      onPointerUp={(event) => {
        if (dragRef.current === null) return;
        const pos = timeAt(event);
        dragRef.current = null;
        void rpc('player.seek', { pos }).catch(() => {});
      }}
      onPointerCancel={() => {
        dragRef.current = null;
      }}
      onClick={(event) => event.stopPropagation()}
    >
      <span className={thin ? 'q-seek__rail is-thin' : 'q-seek__rail'}>
        <span ref={fillRef} className="q-seek__fill" />
      </span>
    </span>
  );

  if (thin) return bar;
  return (
    <div className="q-prog">
      {bar}
      <div className="q-prog__times">
        <span ref={nowRef}>0:00</span>
        <span ref={totalRef}>0:00</span>
      </div>
    </div>
  );
});
