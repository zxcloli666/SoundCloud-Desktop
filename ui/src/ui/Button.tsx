import type { ButtonHTMLAttributes, ReactNode } from 'react';
import './Button.css';

export type ButtonVariant = 'default' | 'primary' | 'ghost' | 'star' | 'update' | 'warn' | 'danger';
export type ButtonSize = 'xs' | 'sm' | 'md';

export type ButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  pill?: boolean;
  icon?: ReactNode;
  children: ReactNode;
};

export function Button({
  variant = 'default',
  size = 'sm',
  pill = false,
  icon,
  className,
  children,
  type = 'button',
  ...rest
}: ButtonProps) {
  const classes = [
    'ui-btn',
    `ui-btn--${variant}`,
    `ui-btn--${size}`,
    pill && 'ui-btn--pill',
    className,
  ]
    .filter(Boolean)
    .join(' ');
  return (
    <button type={type} className={classes} data-ui="button" data-variant={variant} {...rest}>
      {icon && <span className="ui-btn__icon">{icon}</span>}
      <span className="ui-btn__label">{children}</span>
    </button>
  );
}
