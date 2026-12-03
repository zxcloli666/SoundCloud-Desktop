import type { KeyboardEvent } from 'react';
import './Segmented.css';

export type SegmentedOption<T extends string> = {
  value: T;
  label: string;
  disabled?: boolean;
};

export type SegmentedProps<T extends string> = {
  options: ReadonlyArray<SegmentedOption<T>>;
  value: T;
  onChange: (value: T) => void;
  ariaLabel: string;
  className?: string;
};

export function Segmented<T extends string>({
  options,
  value,
  onChange,
  ariaLabel,
  className,
}: SegmentedProps<T>) {
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    const enabled = options.filter((o) => !o.disabled);
    if (enabled.length < 2) return;
    const idx = enabled.findIndex((o) => o.value === value);
    const step = event.key === 'ArrowRight' ? 1 : -1;
    const next = enabled[(idx + step + enabled.length) % enabled.length];
    if (!next) return;
    event.preventDefault();
    event.stopPropagation();
    onChange(next.value);
  };

  const classes = ['ui-segmented', className].filter(Boolean).join(' ');
  return (
    <div
      className={classes}
      data-ui="segmented"
      role="radiogroup"
      aria-label={ariaLabel}
      onKeyDown={onKeyDown}
    >
      {options.map((option) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={selected}
            disabled={option.disabled}
            className={selected ? 'ui-segmented__btn is-active' : 'ui-segmented__btn'}
            onClick={() => onChange(option.value)}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
