import { memo, type ReactNode } from 'react';
import { CloseIcon } from '../../ui';

export const IconTile = memo(function IconTile({
  tone = 'accent',
  children,
}: {
  tone?: 'accent' | 'ok' | 'bad' | 'muted';
  children: ReactNode;
}) {
  return <span className={`vx-tile is-${tone}`}>{children}</span>;
});

export const IslandText = memo(function IslandText({
  title,
  sub,
}: {
  title: string;
  sub?: string;
}) {
  return (
    <div className="vx-text">
      <div className={sub ? 'vx-title is-single' : 'vx-title'}>{title}</div>
      {sub && <div className="vx-sub">{sub}</div>}
    </div>
  );
});

export const IslandAction = memo(function IslandAction({
  onClick,
  primary = false,
  label,
  children,
}: {
  onClick: () => void;
  primary?: boolean;
  label?: string;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={primary ? 'vx-action is-primary' : 'vx-action'}
    >
      {children}
    </button>
  );
});

export const CloseX = memo(function CloseX({
  onClick,
  label,
}: {
  onClick: () => void;
  label: string;
}) {
  return (
    <button type="button" aria-label={label} title={label} onClick={onClick} className="vx-close">
      <CloseIcon size={14} />
    </button>
  );
});

export const Dots = memo(function Dots() {
  return (
    <span aria-hidden="true" className="vx-dots">
      {[0, 1, 2].map((i) => (
        <span key={i} className="vx-dot" style={{ animationDelay: `${i * 0.16}s` }} />
      ))}
    </span>
  );
});

export const KeyCap = memo(function KeyCap({ children }: { children: ReactNode }) {
  return <kbd className="vx-keycap">{children}</kbd>;
});
