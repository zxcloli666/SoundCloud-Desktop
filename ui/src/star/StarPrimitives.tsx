import { memo, type ReactNode } from 'react';

export const StarPanel = memo(function StarPanel({
  children,
  className = '',
  'data-ui': ui,
  step,
  pad = true,
}: {
  children: ReactNode;
  className?: string;
  'data-ui'?: string;
  step?: string;
  pad?: boolean;
}) {
  return (
    <section
      data-ui={ui}
      data-step={step}
      className={`sp-panel ${pad ? 'sp-panel--pad' : ''} ${className}`}
    >
      {children}
    </section>
  );
});

export const StarLabel = memo(function StarLabel({ children }: { children: ReactNode }) {
  return <div className="sp-label">{children}</div>;
});

export const StarTitle = memo(function StarTitle({
  children,
  sub,
}: {
  children: ReactNode;
  sub?: ReactNode;
}) {
  return (
    <div className="sp-title-wrap">
      <h2 className="sp-title">{children}</h2>
      {sub && <p className="sp-subtitle">{sub}</p>}
    </div>
  );
});

export type StarBtnTone = 'primary' | 'ghost' | 'quiet' | 'bad';
export type StarBtnSize = 'sm' | 'md' | 'lg';

export const StarBtn = memo(function StarBtn({
  children,
  onClick,
  tone = 'ghost',
  size = 'md',
  wide = false,
  disabled = false,
  submit = false,
  act,
}: {
  children: ReactNode;
  onClick?: () => void;
  tone?: StarBtnTone;
  size?: StarBtnSize;
  wide?: boolean;
  disabled?: boolean;
  submit?: boolean;
  act?: string;
}) {
  return (
    <button
      type={submit ? 'submit' : 'button'}
      disabled={disabled}
      data-star-act={act}
      onClick={onClick}
      className={`sp-btn sp-btn--${tone} sp-btn--${size}${wide ? ' is-wide' : ''}`}
    >
      {children}
    </button>
  );
});

export const StarRow = memo(function StarRow({
  icon,
  title,
  sub,
  tone = 'plain',
  'data-ui': ui,
  children,
}: {
  icon?: ReactNode;
  title: ReactNode;
  sub?: ReactNode;
  tone?: 'plain' | 'warn' | 'bad';
  'data-ui'?: string;
  children?: ReactNode;
}) {
  return (
    <div data-ui={ui} className="sp-row">
      {icon}
      <div className="sp-row__body">
        <div className="sp-row__title">{title}</div>
        {sub && <div className={`sp-row__sub sp-row__sub--${tone}`}>{sub}</div>}
      </div>
      {children && <div className="sp-row__end">{children}</div>}
    </div>
  );
});

export const StarIconTile = memo(function StarIconTile({
  on = true,
  children,
}: {
  on?: boolean;
  children: ReactNode;
}) {
  return <span className={on ? 'sp-icon-tile is-on' : 'sp-icon-tile'}>{children}</span>;
});

export const AccentSpinner = memo(function AccentSpinner({ size = 18 }: { size?: number }) {
  return <span className="sp-spinner" style={{ width: size, height: size }} aria-hidden="true" />;
});
