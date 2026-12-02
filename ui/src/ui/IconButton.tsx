import type { ButtonHTMLAttributes, CSSProperties, ReactNode } from 'react';
import './IconButton.css';

export type IconButtonVariant = 'ghost' | 'key' | 'primary' | 'solid' | 'subtle';
export type IconButtonSize = 'xs' | 'sm' | 'md' | 'lg' | 'hero';

export type IconButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children'> & {
  variant?: IconButtonVariant;
  size?: IconButtonSize;
  active?: boolean;
  danger?: boolean;
  led?: boolean;
  round?: boolean;
  holdProgress?: number;
  icon: ReactNode;
};

export function IconButton({
  variant = 'ghost',
  size = 'md',
  active = false,
  danger = false,
  led = false,
  round = false,
  holdProgress,
  icon,
  className,
  style,
  type = 'button',
  ...rest
}: IconButtonProps) {
  const holding = typeof holdProgress === 'number' && holdProgress > 0;
  const classes = [
    'ui-icon-btn',
    `ui-icon-btn--${variant}`,
    `ui-icon-btn--${size}`,
    active && 'is-active',
    danger && 'is-danger',
    led && 'has-led',
    round && 'is-round',
    holding && 'is-holding',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  const mergedStyle: CSSProperties | undefined = holding
    ? { ...style, ['--hold-pct' as string]: `${Math.min(100, Math.round(holdProgress * 100))}%` }
    : style;

  return (
    <button
      type={type}
      className={classes}
      style={mergedStyle}
      data-ui="icon-button"
      data-variant={variant}
      data-active={active ? 'true' : undefined}
      {...rest}
    >
      {icon}
    </button>
  );
}
