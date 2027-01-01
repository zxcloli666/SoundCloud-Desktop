import { type CSSProperties, memo, type RefObject, useLayoutEffect } from 'react';
import type { AbLoop, PlayerClock, TrackTrim } from '../core/gen/rpc';
import { formatTime } from './clock';
import { abLoopStyle } from './seekPaint';
import { useSeekController } from './useSeek';
import './Seek.css';

export type SeekVariant = 'waveform' | 'bar';

export type SeekProps = {
  trackUrn?: string | null;
  variant?: SeekVariant;
  bars?: ReadonlyArray<number>;
  barsRef?: RefObject<HTMLDivElement | null>;
  clock?: PlayerClock | undefined;
  liveClock?: boolean;
  playing?: boolean;
  durationSec: number;
  loading?: boolean;
  disabled?: boolean;
  paused?: boolean;
  disconnected?: boolean;
  abLoop?: AbLoop | null;
  trim?: TrackTrim | null;
  showTimes?: boolean;
  timesLayout?: 'below' | 'inline' | 'overlay';
  toggleRemaining?: boolean;
  dataUi?: string;
  ariaLabel: string;
  onSeek: (posSec: number) => void;
  className?: string;
};

const FALLBACK_BARS = Array.from({ length: 52 }, () => 0.14);

export const Seek = memo(function Seek({
  trackUrn,
  variant = 'waveform',
  bars,
  barsRef,
  clock,
  liveClock = false,
  playing,
  durationSec,
  loading = false,
  disabled = false,
  paused = false,
  disconnected = false,
  abLoop = null,
  trim = null,
  showTimes = true,
  timesLayout = 'below',
  toggleRemaining = false,
  dataUi = 'seek',
  ariaLabel,
  onSeek,
  className,
}: SeekProps) {
  const { refs, initialPos, toggleShowRemaining, handlers, onWheel } = useSeekController({
    trackUrn,
    clock,
    liveClock,
    playing,
    durationSec,
    disabled,
    paused,
    bars,
    onSeek,
  });

  useLayoutEffect(() => {
    const track = refs.current.track;
    if (!track) return;
    track.addEventListener('wheel', onWheel, { passive: false });
    return () => track.removeEventListener('wheel', onWheel);
  }, [refs, onWheel]);

  const barValues = bars && bars.length > 0 ? bars : FALLBACK_BARS;
  const abStyle = abLoopStyle(abLoop, durationSec);
  const trimStartPct =
    trim?.start_ms != null && durationSec > 0
      ? Math.max(0, Math.min(100, (trim.start_ms / 1000 / durationSec) * 100))
      : 0;
  const trimEndPct =
    trim?.end_ms != null && durationSec > 0
      ? Math.max(trimStartPct, Math.min(100, (trim.end_ms / 1000 / durationSec) * 100))
      : 100;
  const hasTrim = !disabled && (trim?.start_ms != null || trim?.end_ms != null) && durationSec > 0;
  const inline = timesLayout === 'inline';
  const overlay = timesLayout === 'overlay';
  const rootCls = [
    'ui-seek',
    `ui-seek--${variant}`,
    inline && 'ui-seek--inline',
    overlay && 'ui-seek--overlay',
    disabled && 'is-disabled',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  const interactive = (
    <div
      ref={(el) => {
        refs.current.track = el;
      }}
      className="ui-seek__interactive"
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label={ariaLabel}
      aria-valuemin={0}
      aria-valuemax={Math.round(durationSec)}
      aria-valuenow={Math.round(initialPos)}
      aria-disabled={disabled || undefined}
      {...handlers}
    >
      {variant === 'waveform' ? (
        <div
          ref={(el) => {
            refs.current.bars = el;
            if (barsRef) barsRef.current = el;
          }}
          className={loading ? 'ui-seek__bars is-loading' : 'ui-seek__bars'}
          data-ui="waveform"
        >
          {barValues.map((height, index) => (
            <span
              key={index}
              className={
                disconnected
                  ? 'ui-seek__bar is-bad'
                  : disabled
                    ? 'ui-seek__bar is-flat'
                    : 'ui-seek__bar'
              }
              style={
                {
                  ...(disconnected || disabled
                    ? { height: '2px' }
                    : {
                        transform: `scaleY(${Math.max(12, Math.min(100, Math.round(height * 100))) / 100})`,
                      }),
                  ['--i' as string]: index,
                } as CSSProperties
              }
            />
          ))}
          {!disabled && !loading && (
            <div
              ref={(el) => {
                refs.current.playhead = el;
              }}
              className="ui-seek__playhead"
            />
          )}
          <div
            ref={(el) => {
              refs.current.needle = el;
            }}
            className="ui-seek__needle"
            hidden
          />
          <div
            ref={(el) => {
              refs.current.tip = el;
            }}
            className="ui-seek__tip"
            hidden
          >
            <span
              ref={(el) => {
                refs.current.tipTime = el;
              }}
            />
            <span
              ref={(el) => {
                refs.current.tipDelta = el;
              }}
              className="ui-seek__delta"
            />
          </div>
          {abStyle && !disabled && <div className="ui-seek__ab" style={abStyle} />}
          {hasTrim && trimStartPct > 0 && (
            <div
              className="ui-seek__trim ui-seek__trim--start"
              style={{ width: `${trimStartPct}%` }}
            />
          )}
          {hasTrim && trimEndPct < 100 && (
            <div
              className="ui-seek__trim ui-seek__trim--end"
              style={{ left: `${trimEndPct}%`, width: `${100 - trimEndPct}%` }}
            />
          )}
        </div>
      ) : (
        <div className="ui-seek__rail">
          <div
            ref={(el) => {
              refs.current.fill = el;
            }}
            className="ui-seek__fill"
          />
          {hasTrim && trimStartPct > 0 && (
            <div
              className="ui-seek__trim ui-seek__trim--start"
              style={{ width: `${trimStartPct}%` }}
            />
          )}
          {hasTrim && trimEndPct < 100 && (
            <div
              className="ui-seek__trim ui-seek__trim--end"
              style={{ left: `${trimEndPct}%`, width: `${100 - trimEndPct}%` }}
            />
          )}
        </div>
      )}
    </div>
  );

  const curNode = (
    <span
      ref={(el) => {
        refs.current.cur = el;
      }}
      className={inline ? 'npb-time is-now' : 'ui-seek__cur'}
    >
      {formatTime(initialPos)}
    </span>
  );

  const durNode = toggleRemaining ? (
    <button
      ref={(el) => {
        refs.current.dur = el;
      }}
      type="button"
      className={inline ? 'npb-time ui-seek__dur--btn' : 'ui-seek__dur ui-seek__dur--btn'}
      onClick={toggleShowRemaining}
    >
      {formatTime(durationSec)}
    </button>
  ) : (
    <span className={inline ? 'npb-time' : 'ui-seek__dur'}>{formatTime(durationSec)}</span>
  );

  return (
    <div
      ref={(el) => {
        refs.current.root = el;
      }}
      className={rootCls}
      data-ui={dataUi}
      data-variant={variant}
    >
      {inline && showTimes ? (
        <div className="npb-lane npb-times">
          {curNode}
          {interactive}
          {durNode}
        </div>
      ) : overlay && showTimes ? (
        <div className="ui-seek__overlay-wrap">
          {interactive}
          <span className="ui-seek__overlay-times" aria-hidden="true">
            <span className="deck-time">
              {curNode}
              <span className="deck-time__sep">/</span>
              {durNode}
            </span>
          </span>
        </div>
      ) : (
        <>
          {interactive}
          {showTimes && (
            <div className="ui-seek__times npb-times">
              {curNode}
              {durNode}
            </div>
          )}
        </>
      )}
    </div>
  );
});
