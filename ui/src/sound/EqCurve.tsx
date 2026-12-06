import { memo, type PointerEvent, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { EqBand, Point } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Slider } from '../ui';
import { EqSpectrum } from './EqSpectrum';

const EMPTY_BANDS: EqBand[] = [];
const EMPTY_POINTS: Point[] = [];
const DEFAULT_GAINS = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

export const EqCurve = memo(function EqCurve({ full }: { full: boolean }) {
  const t = useT();
  const enabled = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const curve = useSlice('sound.eq', (s) => s?.curve ?? '');
  const points = useSlice('sound.eq', (s) => s?.points ?? EMPTY_POINTS);
  const gains = useSlice('sound.eq', (s) => s?.gains ?? DEFAULT_GAINS);
  const bands = useSlice('sound.catalog', (c) => c?.eq.bands ?? EMPTY_BANDS);
  const width = useSlice('sound.catalog', (c) => c?.eq.curveWidth ?? 420);
  const height = useSlice('sound.catalog', (c) => c?.eq.curveHeight ?? 140);
  const svgRef = useRef<SVGSVGElement | null>(null);
  const dragBand = useRef<number | null>(null);

  const sendPointer = (e: PointerEvent<SVGSVGElement>, band?: number) => {
    const svg = svgRef.current;
    if (!svg) return;
    const rect = svg.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const x = ((e.clientX - rect.left) / rect.width) * width;
    const y = ((e.clientY - rect.top) / rect.height) * height;
    void rpc('sound.eq_pointer', band !== undefined ? { x, y, band } : { x, y })
      .then((picked) => {
        if (dragBand.current === null) dragBand.current = picked;
      })
      .catch(() => {});
  };

  return (
    <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', gap: 6 }}>
      <div data-ui="sound-eq-curve" className="sound-curve-box">
        <EqSpectrum active={enabled} />
        <svg
          ref={svgRef}
          viewBox={`0 0 ${width} ${height}`}
          preserveAspectRatio="none"
          className="sound-curve-svg"
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            dragBand.current = null;
            sendPointer(e);
          }}
          onPointerMove={(e) => {
            if (e.buttons !== 1) return;
            sendPointer(e, dragBand.current ?? undefined);
          }}
          onPointerUp={() => {
            dragBand.current = null;
          }}
        >
          <line
            x1={0}
            y1={height / 2}
            x2={width}
            y2={height / 2}
            stroke="rgb(var(--ink) / 0.14)"
            strokeDasharray="3 3"
          />
          {curve && (
            <path
              d={curve}
              fill="none"
              stroke={enabled ? 'var(--color-accent)' : 'rgb(var(--ink) / 0.35)'}
              strokeWidth={2.2}
              strokeLinecap="round"
            />
          )}
          {points.map((pt, idx) => (
            <circle
              key={bands[idx]?.hz ?? idx}
              cx={pt.x}
              cy={pt.y}
              r={full ? 5.5 : 4.5}
              fill={enabled ? 'var(--color-accent)' : 'rgb(var(--ink) / 0.5)'}
              stroke="rgb(var(--surface))"
              strokeWidth={1.5}
              onDoubleClick={(e) => {
                e.stopPropagation();
                void rpc('sound.set_eq_band', { band: idx, gain: 0 }).catch(() => {});
              }}
            >
              <title>
                {bands[idx]?.label ?? idx}: {(gains[idx] ?? 0).toFixed(1)} dB
              </title>
            </circle>
          ))}
        </svg>
      </div>
      <div className="sound-bands" aria-label={t('sndEqTitle')}>
        {bands.map((b, idx) => (
          <span key={b.hz} title={`${(gains[idx] ?? 0).toFixed(1)} dB`}>
            {b.label}
          </span>
        ))}
      </div>
    </div>
  );
});

export const EqPreampControl = memo(function EqPreampControl() {
  const t = useT();
  const preamp = useSlice('sound.eq', (s) => s?.preamp ?? null);
  const autoPreamp = useSlice('sound.eq', (s) => s?.autoPreamp ?? 0);
  const clipping = useSlice('sound.eq', (s) => s?.clipping ?? false);
  const bounds = useSlice('sound.catalog', (c) => c?.eq.preamp);
  const current = preamp ?? autoPreamp;

  return (
    <div
      data-ui="sound-preamp"
      data-clipping={clipping ? 'true' : 'false'}
      className="sound-preamp"
    >
      <span className="sound-preamp__val">{current.toFixed(1)}</span>
      <Slider
        orientation="vertical"
        value={current}
        min={bounds?.min ?? -24}
        max={bounds?.max ?? 6}
        step={bounds?.step ?? 0.5}
        ariaLabel={t('sndEqPreamp')}
        onChange={(v) => void rpc('sound.set_eq_preamp', { preamp: v }).catch(() => {})}
        onDoubleClick={() => void rpc('sound.set_eq_preamp', { preamp: null }).catch(() => {})}
      />
      <button
        type="button"
        className="sound-preamp__auto"
        data-active={preamp === null ? 'true' : 'false'}
        title={t('sndEqPreampAuto')}
        onClick={() => void rpc('sound.set_eq_preamp', { preamp: null }).catch(() => {})}
      >
        {t('sndEqAuto')}
      </button>
    </div>
  );
});
