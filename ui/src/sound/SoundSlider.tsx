import { type KeyboardEvent, memo, type PointerEvent, useRef } from 'react';
import { useWheelStep } from './useWheelStep';

export type SoundSliderProps = {
  value: number;
  min: number;
  max: number;
  step: number;
  rest?: number;
  lit: boolean;
  safe?: number;
  hollow?: boolean;
  vertical?: boolean;
  disabled?: boolean;
  label: string;
  dataUi?: string;
  onChange: (value: number) => void;
  onDoubleClick?: () => void;
};

const KEYS: Record<string, 1 | -1> = {
  ArrowUp: 1,
  ArrowRight: 1,
  ArrowDown: -1,
  ArrowLeft: -1,
};

function span(from: number, to: number, vertical: boolean) {
  const low = Math.min(from, to);
  const size = Math.abs(to - from);
  return vertical
    ? { bottom: `${low}%`, height: `${size}%` }
    : { left: `${low}%`, width: `${size}%` };
}

export const SoundSlider = memo(function SoundSlider({
  value,
  min,
  max,
  step,
  rest,
  lit,
  safe,
  hollow = false,
  vertical = false,
  disabled = false,
  label,
  dataUi,
  onChange,
  onDoubleClick,
}: SoundSliderProps) {
  const ref = useRef<HTMLDivElement>(null);
  const place = (at: number) => (max > min ? ((at - min) / (max - min)) * 100 : 0);
  const base = rest ?? min;
  const warn = safe !== undefined && value > safe;

  const send = (raw: number) => {
    const stepped = Number((Math.round(raw / step) * step).toFixed(4));
    const next = Math.min(max, Math.max(min, stepped));
    if (!disabled && next !== value) onChange(next);
  };

  const pick = (event: PointerEvent<HTMLDivElement>) => {
    const box = ref.current?.getBoundingClientRect();
    if (!box || box.width <= 0 || box.height <= 0) return;
    const ratio = vertical
      ? (box.bottom - event.clientY) / box.height
      : (event.clientX - box.left) / box.width;
    send(min + Math.min(1, Math.max(0, ratio)) * (max - min));
  };

  useWheelStep(ref, (direction) => send(value + direction * step));

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const direction = KEYS[event.key];
    if (!direction) return;
    event.preventDefault();
    send(value + direction * step);
  };

  return (
    <div
      ref={ref}
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label={label}
      aria-orientation={vertical ? 'vertical' : 'horizontal'}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={value}
      aria-disabled={disabled || undefined}
      data-ui={dataUi}
      data-lit={lit ? 'true' : undefined}
      data-warn={warn ? 'true' : undefined}
      data-hollow={hollow ? 'true' : undefined}
      data-no-drag=""
      draggable={false}
      className={vertical ? 'snd-slider is-vertical' : 'snd-slider'}
      onPointerDown={(event) => {
        if (event.button !== 0 || disabled) return;
        event.preventDefault();
        event.currentTarget.focus({ preventScroll: true });
        event.currentTarget.setPointerCapture(event.pointerId);
        pick(event);
      }}
      onPointerMove={(event) => {
        if (event.currentTarget.hasPointerCapture(event.pointerId)) pick(event);
      }}
      onDoubleClick={onDoubleClick}
      onKeyDown={onKeyDown}
    >
      <span className="snd-slider__track">
        <span className="snd-slider__range" style={span(place(base), place(value), vertical)} />
        {warn && safe !== undefined && (
          <span className="snd-slider__warn" style={span(place(safe), place(value), vertical)} />
        )}
        {rest !== undefined && (
          <span
            className="snd-slider__rest"
            style={vertical ? { bottom: `${place(rest)}%` } : { left: `${place(rest)}%` }}
          />
        )}
      </span>
      <span
        className="snd-slider__thumb"
        style={vertical ? { bottom: `${place(value)}%` } : { left: `${place(value)}%` }}
      />
    </div>
  );
});
