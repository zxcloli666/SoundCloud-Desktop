import { type ButtonHTMLAttributes, forwardRef, type ReactNode } from 'react';
import './Chip.css';

export type ChipProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
  icon?: ReactNode;
  label: ReactNode;
  active?: boolean;
  toggle?: boolean;
  trailing?: ReactNode;
  dataUi?: string;
};

export const Chip = forwardRef<HTMLButtonElement, ChipProps>(function Chip(
  {
    icon,
    label,
    active = false,
    toggle = false,
    trailing,
    dataUi = 'chip',
    className,
    type = 'button',
    ...rest
  },
  ref,
) {
  const cls = ['ui-chip', toggle && 'ui-chip--toggle', active && 'is-active', className]
    .filter(Boolean)
    .join(' ');
  return (
    <button
      ref={ref}
      type={type}
      data-ui={dataUi}
      data-on={active ? 'true' : undefined}
      data-active={active ? 'true' : undefined}
      aria-pressed={toggle ? active : undefined}
      className={cls}
      {...rest}
    >
      {icon && <span className="ui-chip__icon">{icon}</span>}
      <span className="ui-chip__label">{label}</span>
      {trailing}
      {toggle && <span className="ui-chip__switch" aria-hidden="true" />}
    </button>
  );
});
