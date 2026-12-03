import {
  type CSSProperties,
  type KeyboardEvent,
  memo,
  type PointerEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
  type WheelEvent,
} from 'react';
import type { AbLoop, PlayerClock } from '../core/gen/rpc';
import { extrapolatePosition, formatSignedDelta, formatTime } from './clock';
import { clampPos, paintSeek, ratioFromClientX } from './seekPaint';
import './Seek.css';

export type SeekVariant = 'waveform' | 'bar';

export type SeekProps = {
  variant?: SeekVariant;
  bars?: ReadonlyArray<number>;
  clock: PlayerClock | undefined;
  durationSec: number;
  loading?: boolean;
  disabled?: boolean;
  disconnected?: boolean;
  abLoop?: AbLoop | null;
  showTimes?: boolean;
  toggleRemaining?: boolean;
  ariaLabel: string;
  onSeek: (posSec: number) => void;
  className?: string;
};

const FALLBACK_BARS = Array.from({ length: 52 }, () => 0.14);
const WHEEL_COMMIT_MS = 180;

export const Seek = memo(function Seek({
  variant = 'waveform',
  bars,
  clock,
  durationSec,
  loading = false,
  disabled = false,
  disconnected = false,
  abLoop = null,
  showTimes = true,
  toggleRemaining = false,
  ariaLabel,
  onSeek,
  className,
}: SeekProps) {
  const trackRef = useRef<HTMLDivElement | null>(null);
  const barsRef = useRef<HTMLDivElement | null>(null);
  const playheadRef = useRef<HTMLDivElement | null>(null);
  const fillRef = useRef<HTMLDivElement | null>(null);
  const curRef = useRef<HTMLSpanElement | null>(null);
  const durRef = useRef<HTMLButtonElement | null>(null);
  const clockRef = useRef(clock);
  const durationRef = useRef(durationSec);
  const dragPosRef = useRef<number | null>(null);
  const wheelPosRef = useRef<number | null>(null);
  const wheelTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const hoverRatioRef = useRef<number | null>(null);
  const showRemainingRef = useRef(false);

  const [hoverRatio, setHoverRatio] = useState<number | null>(null);
  const [hoverDelta, setHoverDelta] = useState<number>(0);
  const [showRemaining, setShowRemaining] = useState(false);

  clockRef.current = clock;
  durationRef.current = durationSec;
  showRemainingRef.current = showRemaining;

  const paint = useCallback((nowMs: number) => {
    paintSeek(
      {
        barsEl: barsRef.current,
        playheadEl: playheadRef.current,
        fillEl: fillRef.current,
        curEl: curRef.current,
        durEl: durRef.current,
      },
      {
        clock: clockRef.current,
        durationSec: durationRef.current,
        overridePos: dragPosRef.current ?? wheelPosRef.current,
        hoverRatio: hoverRatioRef.current,
        showRemaining: showRemainingRef.current,
        nowMs,
      },
    );
  }, []);

  useEffect(() => {
    void bars;
    void durationSec;
    void showRemaining;
    paint(Date.now());
    if (disabled || !clock?.playing) return;
    let raf = 0;
    const tick = () => {
      if (document.visibilityState !== 'hidden') paint(Date.now());
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [clock, durationSec, disabled, bars, showRemaining, paint]);

  useEffect(() => {
    return () => {
      if (wheelTimerRef.current !== null) clearTimeout(wheelTimerRef.current);
    };
  }, []);

  const updateHover = (ratio: number | null) => {
    hoverRatioRef.current = ratio;
    setHoverRatio(ratio);
    if (ratio !== null && durationSec > 0) {
      const current = extrapolatePosition(clockRef.current, durationSec);
      setHoverDelta(ratio * durationSec - current);
    }
    paint(Date.now());
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (disabled || durationSec <= 0 || event.button !== 0 || !trackRef.current) return;
    trackRef.current.setPointerCapture(event.pointerId);
    const ratio = ratioFromClientX(trackRef.current, event.clientX);
    dragPosRef.current = ratio * durationSec;
    updateHover(ratio);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (disabled || durationSec <= 0 || !trackRef.current) return;
    const ratio = ratioFromClientX(trackRef.current, event.clientX);
    if (dragPosRef.current !== null) dragPosRef.current = ratio * durationSec;
    updateHover(ratio);
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    if (dragPosRef.current === null) return;
    const pos = dragPosRef.current;
    dragPosRef.current = null;
    if (trackRef.current?.hasPointerCapture(event.pointerId)) {
      trackRef.current.releasePointerCapture(event.pointerId);
    }
    onSeek(clampPos(pos, durationSec));
    paint(Date.now());
  };

  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    if (disabled || durationSec <= 0) return;
    event.preventDefault();
    const step = event.shiftKey ? 1 : 5;
    const dir = event.deltaY < 0 || event.deltaX > 0 ? 1 : -1;
    const base = wheelPosRef.current ?? extrapolatePosition(clockRef.current, durationSec);
    const next = clampPos(base + dir * step, durationSec);
    wheelPosRef.current = next;
    updateHover(next / durationSec);
    if (wheelTimerRef.current !== null) clearTimeout(wheelTimerRef.current);
    wheelTimerRef.current = setTimeout(() => {
      const target = wheelPosRef.current;
      wheelPosRef.current = null;
      wheelTimerRef.current = null;
      if (target !== null) onSeek(target);
      updateHover(null);
    }, WHEEL_COMMIT_MS);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (disabled || durationSec <= 0) return;
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    event.stopPropagation();
    const step = event.shiftKey ? 15 : 5;
    const dir = event.key === 'ArrowRight' ? 1 : -1;
    const current = extrapolatePosition(clockRef.current, durationSec);
    onSeek(clampPos(current + dir * step, durationSec));
  };

  const barValues = bars && bars.length > 0 ? bars : FALLBACK_BARS;
  const abStyle: CSSProperties | undefined =
    abLoop && durationSec > 0
      ? {
          left: `${Math.max(0, Math.min(100, (abLoop.a / durationSec) * 100))}%`,
          width: `${Math.max(
            2,
            Math.min(100, (((abLoop.b ?? durationSec) - abLoop.a) / durationSec) * 100),
          )}%`,
        }
      : undefined;

  const hoverTime = hoverRatio !== null && durationSec > 0 ? hoverRatio * durationSec : 0;
  const hoverPct = hoverRatio !== null ? Math.max(8, Math.min(92, hoverRatio * 100)) : 50;
  const rootClasses = [
    'ui-seek',
    `ui-seek--${variant}`,
    hoverRatio !== null && 'is-hover',
    disabled && 'is-disabled',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className={rootClasses} data-ui="seek" data-variant={variant}>
      <div
        ref={trackRef}
        className="ui-seek__interactive"
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label={ariaLabel}
        aria-valuemin={0}
        aria-valuemax={Math.round(durationSec)}
        aria-valuenow={Math.round(extrapolatePosition(clock, durationSec))}
        aria-disabled={disabled || undefined}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onPointerLeave={() => {
          if (dragPosRef.current === null) updateHover(null);
        }}
        onWheel={onWheel}
        onKeyDown={onKeyDown}
      >
        {variant === 'waveform' ? (
          <div ref={barsRef} className={loading ? 'ui-seek__bars is-loading' : 'ui-seek__bars'}>
            {barValues.map((height, index) => {
              const barClass = disconnected
                ? 'ui-seek__bar is-bad'
                : disabled
                  ? 'ui-seek__bar is-flat'
                  : 'ui-seek__bar';
              const barHeight =
                disconnected || disabled
                  ? '2px'
                  : `${Math.max(12, Math.min(100, Math.round(height * 100)))}%`;
              return (
                <span
                  key={index}
                  className={barClass}
                  style={{ height: barHeight, ['--i' as string]: index } as CSSProperties}
                />
              );
            })}
            {!disabled && !loading && <div ref={playheadRef} className="ui-seek__playhead" />}
            {hoverRatio !== null && !disabled && (
              <>
                <div
                  className="ui-seek__needle"
                  style={{ left: `${(hoverRatio * 100).toFixed(3)}%` }}
                />
                <div className="ui-seek__tip" style={{ left: `${hoverPct.toFixed(2)}%` }}>
                  <span>{formatTime(hoverTime)}</span>
                  <span className="ui-seek__delta">{formatSignedDelta(hoverDelta)}</span>
                </div>
              </>
            )}
            {abStyle && !disabled && <div className="ui-seek__ab" style={abStyle} />}
          </div>
        ) : (
          <div className="ui-seek__rail">
            <div ref={fillRef} className="ui-seek__fill" />
          </div>
        )}
      </div>
      {showTimes && (
        <div className="ui-seek__times">
          <span ref={curRef} className="ui-seek__cur">
            {formatTime(extrapolatePosition(clock, durationSec))}
          </span>
          {toggleRemaining ? (
            <button
              ref={durRef}
              type="button"
              className="ui-seek__dur ui-seek__dur--btn"
              onClick={() => setShowRemaining((prev) => !prev)}
            >
              {formatTime(durationSec)}
            </button>
          ) : (
            <span className="ui-seek__dur">{formatTime(durationSec)}</span>
          )}
        </div>
      )}
    </div>
  );
});
