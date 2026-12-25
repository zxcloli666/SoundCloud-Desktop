import { memo, type ReactNode } from 'react';
import { InfoCircleIcon, StarIcon, Switch } from '../ui';

export type ButtonTone = 'default' | 'accent' | 'brand' | 'erase' | 'danger' | 'quiet';

export const SettingsInfo = memo(function SettingsInfo({ text }: { text: ReactNode }) {
  return (
    <span data-ui="settings-info" tabIndex={0} className="set-info">
      <InfoCircleIcon size={14} />
      <span role="tooltip" className="set-tip">
        {text}
      </span>
    </span>
  );
});

export const SettingsRow = memo(function SettingsRow({
  title,
  desc,
  info,
  value,
  stacked = false,
  children,
}: {
  title: ReactNode;
  desc?: ReactNode;
  info?: ReactNode;
  value?: ReactNode;
  stacked?: boolean;
  children?: ReactNode;
}) {
  return (
    <div
      data-ui="settings-row"
      className={stacked ? 'set-row set-row--stacked' : 'set-row set-row--inline'}
    >
      <div className="set-row__head">
        <div className="set-row__title">
          <span>{title}</span>
          {info && <SettingsInfo text={info} />}
          {value && <span className="set-row__val">{value}</span>}
        </div>
        {desc && <p className="set-row__desc">{desc}</p>}
      </div>
      {children && <div className="set-row__ctrl">{children}</div>}
    </div>
  );
});

export const SettingsDivider = memo(function SettingsDivider() {
  return <div className="set-rule-top" />;
});

export const SettingsCard = memo(function SettingsCard({
  title,
  desc,
  info,
  icon,
  action,
  children,
}: {
  title: string;
  desc?: string;
  info?: ReactNode;
  icon?: ReactNode;
  action?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <section data-ui="card" className="set-panel">
      <header className="set-card-head">
        <div className="set-card-head__lead">
          {icon && <span className="set-card-icon">{icon}</span>}
          <div className="set-card-head__text">
            <div className="set-card-head__row">
              <h3 className="set-card-title">{title}</h3>
              {info && <SettingsInfo text={info} />}
            </div>
            {desc && <p className="set-card-desc">{desc}</p>}
          </div>
        </div>
        {action && <div className="set-card-head__act">{action}</div>}
      </header>
      {children && <div className="set-body set-rule-top">{children}</div>}
    </section>
  );
});

export const SettingsBlock = memo(function SettingsBlock({
  children,
  className = '',
  mark,
}: {
  children: ReactNode;
  className?: string;
  mark?: string;
}) {
  return (
    <div data-ui={mark} className={`set-row set-block ${className}`}>
      {children}
    </div>
  );
});

export type SegmentOption<T extends string> = {
  id: T;
  label: string;
  disabled?: boolean;
  adornment?: ReactNode;
  holds?: readonly string[];
};

export function SettingsSegmented<T extends string>({
  value,
  options,
  onChange,
  columns,
  full = false,
  className = '',
}: {
  value: T;
  options: ReadonlyArray<SegmentOption<T>>;
  onChange: (next: T) => void;
  columns?: number;
  full?: boolean;
  className?: string;
}) {
  return (
    <div
      data-ui="segmented"
      role="radiogroup"
      className={`set-seg ${full ? 'set-seg--full' : ''} ${className}`}
      style={
        columns
          ? { gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`, gridAutoFlow: 'row' }
          : undefined
      }
    >
      {options.map((opt) => {
        const active = opt.id === value;
        return (
          <button
            key={opt.id}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={opt.disabled}
            data-ui="segment"
            data-value={opt.id}
            data-active={active ? 'true' : 'false'}
            data-search-holds={opt.holds?.join('\n')}
            onClick={() => onChange(opt.id)}
            className="set-seg-item"
          >
            <span className="set-truncate">{opt.label}</span>
            {opt.adornment}
          </button>
        );
      })}
    </div>
  );
}

export const SettingsRange = memo(function SettingsRange({
  value,
  min,
  max,
  step,
  disabled = false,
  ariaLabel,
  onChange,
}: {
  value: number;
  min: number;
  max: number;
  step: number;
  disabled?: boolean;
  ariaLabel?: string;
  onChange: (next: number) => void;
}) {
  const fill = max > min ? Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100)) : 0;
  return (
    <input
      type="range"
      min={min}
      max={max}
      step={step}
      value={value}
      disabled={disabled}
      aria-label={ariaLabel}
      onChange={(e) => onChange(Number(e.target.value))}
      style={{
        background: `linear-gradient(to right, var(--color-accent) ${fill}%, rgb(var(--ink) / 0.12) ${fill}%)`,
      }}
      className="set-range"
    />
  );
});

export const SettingsButton = memo(function SettingsButton({
  icon,
  label,
  tone = 'default',
  disabled = false,
  pressed,
  onClick,
  className = '',
}: {
  icon?: ReactNode;
  label?: ReactNode;
  tone?: ButtonTone;
  disabled?: boolean;
  pressed?: boolean;
  onClick: () => void;
  className?: string;
}) {
  return (
    <button
      type="button"
      data-ui="button"
      data-tone={tone === 'default' ? undefined : tone}
      aria-pressed={pressed}
      disabled={disabled}
      onClick={onClick}
      className={`set-btn ${className}`}
    >
      {icon}
      {label}
    </button>
  );
});

export const PremiumBadge = memo(function PremiumBadge() {
  return (
    <span className="set-star-badge">
      <StarIcon size={10} filled />
      <span>Star</span>
    </span>
  );
});

export const LockedToggle = memo(function LockedToggle() {
  return <Switch checked={false} onChange={() => {}} disabled />;
});

export const SettingsChip = memo(function SettingsChip({
  children,
  tone,
}: {
  children: ReactNode;
  tone?: 'ok' | 'warn' | 'bad' | 'accent';
}) {
  return (
    <span className="set-chip" data-tone={tone}>
      {children}
    </span>
  );
});
