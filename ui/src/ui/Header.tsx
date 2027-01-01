import type { ReactNode } from 'react';
import { IconButton } from './IconButton';
import { ChevronLeftIcon } from './ShellIcons';
import './Header.css';

export type HeaderProps = {
  title: ReactNode;
  subtitle?: ReactNode;
  icon?: ReactNode;
  onBack?: () => void;
  backLabel?: string;
  actions?: ReactNode;
  dataUi?: string;
  className?: string;
};

export function Header({
  title,
  subtitle,
  icon,
  onBack,
  backLabel,
  actions,
  dataUi = 'header',
  className,
}: HeaderProps) {
  return (
    <header className={['ui-header', className].filter(Boolean).join(' ')} data-ui={dataUi}>
      <div className="ui-header__lead">
        {onBack && (
          <IconButton
            variant="ghost"
            size="md"
            aria-label={backLabel ?? 'Back'}
            icon={<ChevronLeftIcon size={16} />}
            data-ui="back"
            onClick={onBack}
          />
        )}
        {icon && <span className="ui-header__icon">{icon}</span>}
        <div className="ui-header__text">
          <h1 className="ui-header__title">{title}</h1>
          {subtitle && <p className="ui-header__sub">{subtitle}</p>}
        </div>
      </div>
      {actions && <div className="ui-header__actions">{actions}</div>}
    </header>
  );
}
