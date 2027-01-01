import './Meter.css';

export type MeterTone = 'info' | 'warn' | 'star' | 'danger' | 'accent' | 'ok';
export type MeterSize = 'sm' | 'md';

export type MeterProps = {
  value?: number;
  indeterminate?: boolean;
  tone?: MeterTone;
  size?: MeterSize;
  label?: string;
  className?: string;
};

export function Meter({
  value = 0,
  indeterminate = false,
  tone = 'info',
  size = 'md',
  label,
  className,
}: MeterProps) {
  const clamped = Math.max(0, Math.min(1, Number.isFinite(value) ? value : 0));
  const classes = ['ui-meter', `ui-meter--${size}`, className].filter(Boolean).join(' ');
  const fillClasses = [
    'ui-meter__fill',
    `ui-meter__fill--${tone}`,
    indeterminate && 'is-indeterminate',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div
      className={classes}
      data-ui="meter"
      data-tone={tone}
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={indeterminate ? undefined : Math.round(clamped * 100)}
    >
      <div
        className={fillClasses}
        style={indeterminate ? undefined : { transform: `scaleX(${clamped})` }}
      />
    </div>
  );
}
