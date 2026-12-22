import {
  type KeyboardEvent,
  memo,
  type PointerEvent,
  useCallback,
  useEffect,
  useRef,
  type WheelEvent,
} from 'react';
import './Slider.css';

export type SliderProps = {
  value?: number;
  readValue?: () => number;
  subscribeValue?: (listener: () => void) => () => void;
  min?: number;
  max?: number;
  step?: number;
  snapPoints?: readonly number[];
  snapRadius?: number;
  warnAbove?: number;
  orientation?: 'horizontal' | 'vertical';
  ariaLabel: string;
  title?: string;
  dataUi?: string;
  className?: string;
  formatTip?: ((value: number) => string) | null;
  onChange: (value: number) => void;
  onDoubleClick?: () => void;
};

function defaultFormatTip(value: number): string {
  return `${Math.round(value)}%`;
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

export function snapValue(
  raw: number,
  min: number,
  max: number,
  step: number,
  points: readonly number[] | undefined,
  radius: number,
  bypass: boolean,
): number {
  const bounded = clamp(raw, min, max);
  if (!bypass && points && points.length > 0) {
    for (const point of points) {
      if (Math.abs(bounded - point) <= radius) return clamp(point, min, max);
    }
  }
  const stepped = Number((Math.round(bounded / step) * step).toFixed(6));
  return clamp(stepped, min, max);
}

export const Slider = memo(function Slider({
  value,
  readValue,
  subscribeValue,
  min = 0,
  max = 100,
  step = 1,
  snapPoints,
  snapRadius,
  warnAbove,
  orientation = 'horizontal',
  ariaLabel,
  title,
  dataUi = 'slider',
  className,
  formatTip = defaultFormatTip,
  onChange,
  onDoubleClick,
}: SliderProps) {
  const rootRef = useRef<HTMLDivElement | null>(null);
  const fillRef = useRef<HTMLDivElement | null>(null);
  const thumbRef = useRef<HTMLDivElement | null>(null);
  const tipRef = useRef<HTMLSpanElement | null>(null);
  const draggingRef = useRef(false);
  const currentRef = useRef(readValue ? readValue() : (value ?? min));

  const vertical = orientation === 'vertical';
  const span = Math.max(1e-6, max - min);
  const resolvedSnapRadius = snapRadius ?? span * 0.02;

  const paint = useCallback(
    (next: number) => {
      currentRef.current = next;
      const ratio = clamp((next - min) / span, 0, 1);
      const pct = `${(ratio * 100).toFixed(2)}%`;
      const warn = warnAbove !== undefined && next > warnAbove;

      if (rootRef.current) {
        rootRef.current.setAttribute('aria-valuenow', String(Number(next.toFixed(4))));
        rootRef.current.toggleAttribute('data-warn', warn);
      }
      if (fillRef.current) {
        if (vertical) fillRef.current.style.height = pct;
        else fillRef.current.style.width = pct;
      }
      if (thumbRef.current) {
        if (vertical) thumbRef.current.style.bottom = pct;
        else thumbRef.current.style.left = pct;
      }
      if (tipRef.current && formatTip) {
        tipRef.current.textContent = formatTip(next);
      }
    },
    [formatTip, min, span, vertical, warnAbove],
  );

  useEffect(() => {
    if (subscribeValue && readValue) {
      paint(readValue());
      return subscribeValue(() => {
        if (!draggingRef.current) paint(readValue());
      });
    }
    if (value !== undefined) paint(value);
  }, [value, readValue, subscribeValue, paint]);

  const applyClientPos = (clientX: number, clientY: number, bypassSnap: boolean) => {
    const el = rootRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = vertical
      ? rect.height > 0
        ? (rect.bottom - clientY) / rect.height
        : 0
      : rect.width > 0
        ? (clientX - rect.left) / rect.width
        : 0;
    const raw = min + clamp(ratio, 0, 1) * span;
    const next = snapValue(raw, min, max, step, snapPoints, resolvedSnapRadius, bypassSnap);
    paint(next);
    onChange(next);
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.focus({ preventScroll: true });
    event.currentTarget.setPointerCapture(event.pointerId);
    draggingRef.current = true;
    rootRef.current?.setAttribute('data-dragging', 'true');
    applyClientPos(event.clientX, event.clientY, event.shiftKey);
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    applyClientPos(event.clientX, event.clientY, event.shiftKey);
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    draggingRef.current = false;
    rootRef.current?.removeAttribute('data-dragging');
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };

  const onWheel = (event: WheelEvent<HTMLDivElement>) => {
    event.preventDefault();
    const delta = event.shiftKey ? step : step * 5;
    const dir = event.deltaY < 0 || event.deltaX > 0 ? 1 : -1;
    const stepped = Number(
      (Math.round((currentRef.current + dir * delta) / step) * step).toFixed(6),
    );
    const next = clamp(stepped, min, max);
    paint(next);
    onChange(next);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const key = event.key;
    if (key !== 'ArrowUp' && key !== 'ArrowDown' && key !== 'ArrowLeft' && key !== 'ArrowRight') {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    const delta = event.shiftKey ? step : step * 5;
    const dir = key === 'ArrowUp' || key === 'ArrowRight' ? 1 : -1;
    const stepped = Number(
      (Math.round((currentRef.current + dir * delta) / step) * step).toFixed(6),
    );
    const next = clamp(stepped, min, max);
    paint(next);
    onChange(next);
  };

  const classes = [
    'ui-slider',
    vertical ? 'ui-slider--vertical' : 'ui-slider--horizontal',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div
      ref={rootRef}
      className={classes}
      data-ui={dataUi}
      data-no-drag=""
      draggable={false}
      role="slider"
      tabIndex={0}
      aria-label={ariaLabel}
      aria-orientation={orientation}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={Number(currentRef.current.toFixed(4))}
      title={title}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      onDoubleClick={onDoubleClick}
      onWheel={onWheel}
      onKeyDown={onKeyDown}
    >
      <div className="ui-slider__track">
        <div ref={fillRef} className="ui-slider__fill" />
        {snapPoints?.map((point) => {
          if (point <= min || point >= max) return null;
          const pct = `${((point - min) / span) * 100}%`;
          return (
            <span
              key={point}
              className="ui-slider__tick"
              style={vertical ? { bottom: pct } : { left: pct }}
            />
          );
        })}
      </div>
      <div ref={thumbRef} className="ui-slider__thumb">
        {formatTip && <span ref={tipRef} className="ui-slider__tip" aria-hidden="true" />}
      </div>
    </div>
  );
});
