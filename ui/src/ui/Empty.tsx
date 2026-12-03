import type { ReactNode } from 'react';
import { Button } from './Button';
import './Empty.css';

export type EmptyProps = {
  icon?: ReactNode;
  title: ReactNode;
  hint?: ReactNode;
  actionLabel?: string;
  actionIcon?: ReactNode;
  onAction?: () => void;
  secondaryLabel?: string;
  onSecondary?: () => void;
  compact?: boolean;
  dataUi?: string;
  className?: string;
};

export function Empty({
  icon,
  title,
  hint,
  actionLabel,
  actionIcon,
  onAction,
  secondaryLabel,
  onSecondary,
  compact = false,
  dataUi = 'empty',
  className,
}: EmptyProps) {
  const classes = ['ui-empty', compact && 'ui-empty--compact', className].filter(Boolean).join(' ');
  return (
    <div className={classes} data-ui={dataUi}>
      {icon && <div className="ui-empty__glyph">{icon}</div>}
      <div className="ui-empty__copy">
        <div className="ui-empty__title">{title}</div>
        {hint && <div className="ui-empty__hint">{hint}</div>}
      </div>
      {(actionLabel || secondaryLabel) && (
        <div className="ui-empty__actions">
          {actionLabel && onAction && (
            <Button variant="primary" size="md" pill icon={actionIcon} onClick={onAction}>
              {actionLabel}
            </Button>
          )}
          {secondaryLabel && onSecondary && (
            <Button variant="ghost" size="md" pill onClick={onSecondary}>
              {secondaryLabel}
            </Button>
          )}
        </div>
      )}
    </div>
  );
}
