import { type KeyboardEvent, memo, type PointerEvent, useId, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { EqBand, Point } from '../core/gen/rpc';
import { useT } from '../i18n';
import { EqSpectrum } from './EqSpectrum';
import { sameList } from './same';
import { useWheelStep } from './useWheelStep';

const EMPTY_BANDS: EqBand[] = [];
const EMPTY_POINTS: Point[] = [];
const EMPTY_TEXTS: string[] = [];
const FLAT = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KEYS: Record<string, 1 | -1> = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 };

function bandOf(target: EventTarget | null): number | null {
  const raw = target instanceof HTMLElement ? target.dataset.band : undefined;
  return raw === undefined ? null : Number(raw);
}

export const EqCurve = memo(function EqCurve({ full }: { full: boolean }) {
  const t = useT();
  const fill = useId();
  const plot = useRef<HTMLDivElement>(null);
  const on = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const curve = useSlice('sound.eq', (s) => s?.curve ?? '');
  const points = useSlice('sound.eq', (s) => s?.points ?? EMPTY_POINTS);
  const gains = useSlice('sound.eq', (s) => s?.gains ?? FLAT);
  const bands = useSlice('sound.catalog', (c) => c?.eq.bands ?? EMPTY_BANDS);
  const width = useSlice('sound.catalog', (c) => c?.eq.curve_width ?? 400);
  const height = useSlice('sound.catalog', (c) => c?.eq.curve_height ?? 100);
  const step = useSlice('sound.catalog', (c) => c?.eq.gain.step ?? 0.5);
  const texts = useSlice('ui.sound', (s) => s?.gains ?? EMPTY_TEXTS, sameList);
  const top = useSlice('ui.sound', (s) => s?.gain_top ?? '');
  const bottom = useSlice('ui.sound', (s) => s?.gain_bottom ?? '');
  const [held, setHeld] = useState<number | null>(null);
  const [hover, setHover] = useState<number | null>(null);
  const lit = held ?? hover;

  const nudge = (band: number, direction: 1 | -1) => {
    const gain = (gains[band] ?? 0) + direction * step;
    void rpc('sound.set_eq_band', { band, gain }).catch(() => {});
  };

  const drag = (event: PointerEvent<HTMLDivElement>, band: number) => {
    const box = plot.current?.getBoundingClientRect();
    if (!box || box.width <= 0 || box.height <= 0) return;
    const x = (event.clientX - box.left) / box.width;
    const y = (event.clientY - box.top) / box.height;
    void rpc('sound.eq_pointer', { x, y, band }).catch(() => {});
  };

  useWheelStep(plot, (direction, event) => {
    const band = bandOf(event.target) ?? lit;
    if (band !== null) nudge(band, direction);
  });

  const onKey = (event: KeyboardEvent<HTMLSpanElement>, band: number) => {
    const direction = KEYS[event.key];
    if (!direction) return;
    event.preventDefault();
    nudge(band, direction);
  };

  return (
    <div className="sound-curve" data-ui="sound-eq-curve" data-full={full ? 'true' : undefined}>
      <div
        ref={plot}
        className="sound-plot"
        data-on={on ? 'true' : undefined}
        data-no-drag=""
        onPointerDown={(event) => {
          const band = bandOf(event.target);
          if (event.button !== 0 || band === null) return;
          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          setHeld(band);
          drag(event, band);
        }}
        onPointerMove={(event) => {
          if (held !== null) drag(event, held);
        }}
        onPointerUp={() => setHeld(null)}
        onPointerCancel={() => setHeld(null)}
        onPointerLeave={() => setHover(null)}
        onDoubleClick={() => {
          if (lit !== null) void rpc('sound.set_eq_band', { band: lit, gain: 0 }).catch(() => {});
        }}
      >
        <EqSpectrum />
        <svg
          viewBox={`0 0 ${width} ${height}`}
          preserveAspectRatio="none"
          aria-hidden="true"
          className="sound-plot__svg"
        >
          <defs>
            <linearGradient id={fill} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stopColor="var(--color-accent)" stopOpacity="0.42" />
              <stop offset="1" stopColor="var(--color-accent)" stopOpacity="0.02" />
            </linearGradient>
          </defs>
          <line
            x1="0"
            x2={width}
            y1={height / 2}
            y2={height / 2}
            className="sound-plot__zero"
            vectorEffect="non-scaling-stroke"
          />
          {curve && <path d={`${curve}L${width} ${height}L0 ${height}Z`} fill={`url(#${fill})`} />}
          {curve && (
            <path d={curve} className="sound-plot__line" vectorEffect="non-scaling-stroke" />
          )}
        </svg>
        <div className="sound-plot__hits">
          {bands.map((band, index) => (
            <span key={band.hz} data-band={index} onPointerEnter={() => setHover(index)} />
          ))}
        </div>
        {points.map((point, index) => (
          <span
            key={bands[index]?.hz ?? index}
            role="slider"
            tabIndex={0}
            data-band={index}
            data-lit={lit === index ? 'true' : undefined}
            aria-label={bands[index]?.label}
            aria-valuenow={gains[index] ?? 0}
            aria-valuetext={t('sndDb', { value: texts[index] ?? '' })}
            className="sound-plot__dot"
            style={{ left: `${point.x * 100}%`, top: `${point.y * 100}%` }}
            onKeyDown={(event) => onKey(event, index)}
            onFocus={() => setHover(index)}
            onBlur={() => setHover(null)}
          />
        ))}
        {full && (
          <span className="sound-plot__scale" aria-hidden="true">
            <span>{t('sndDb', { value: top })}</span>
            <span>{t('sndDb', { value: bottom })}</span>
          </span>
        )}
        {!full && lit !== null && points[lit] && (
          <span
            className="sound-plot__tip"
            style={{ left: `clamp(18px, ${points[lit].x * 100}%, calc(100% - 18px))` }}
          >
            {texts[lit]}
          </span>
        )}
      </div>
      <div className="sound-bands" aria-hidden="true">
        {bands.map((band, index) => (
          <span key={band.hz} data-lit={lit === index ? 'true' : undefined}>
            {full && (
              <span
                className="sound-bands__gain"
                data-zero={gains[index] === 0 ? 'true' : undefined}
              >
                {texts[index]}
              </span>
            )}
            <span className="sound-bands__hz">{band.label}</span>
          </span>
        ))}
      </div>
    </div>
  );
});
