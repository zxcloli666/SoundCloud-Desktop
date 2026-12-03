import type { ButtonHTMLAttributes, ReactNode } from 'react';
import { CheckIcon } from './Icons';
import './Row.css';

export type RowProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
  icon?: ReactNode;
  label: ReactNode;
  hint?: ReactNode;
  checked?: boolean;
  dot?: boolean;
  trailing?: ReactNode;
};

export function Row({
  icon,
  label,
  hint,
  checked = false,
  dot = false,
  trailing,
  className,
  type = 'button',
  role = 'menuitem',
  ...rest
}: RowProps) {
  const classes = ['ui-row', className].filter(Boolean).join(' ');
  return (
    <button
      type={type}
      role={role}
      className={classes}
      data-ui="row"
      data-checked={checked ? 'true' : undefined}
      {...rest}
    >
      <span className="ui-row__left">
        {icon && <span className="ui-row__icon">{icon}</span>}
        <span className="ui-row__label">{label}</span>
      </span>
      {(hint || checked || dot || trailing) && (
        <span className="ui-row__right">
          {dot && <span className="ui-row__dot" aria-hidden="true" />}
          {hint && <span className="ui-row__hint">{hint}</span>}
          {trailing}
          {checked && (
            <span className="ui-row__check" aria-hidden="true">
              <CheckIcon size={13} />
            </span>
          )}
        </span>
      )}
    </button>
  );
}
