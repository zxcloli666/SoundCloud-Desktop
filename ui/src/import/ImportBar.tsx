import { memo } from 'react';
import './ImportBar.css';

export const ImportBar = memo(function ImportBar({
  pct,
  indeterminate,
  size = 'md',
}: {
  pct: number;
  indeterminate: boolean;
  size?: 'sm' | 'md';
}) {
  const clamped = Math.max(0, Math.min(100, pct));
  return (
    <span className={size === 'sm' ? 'imp-bar is-sm' : 'imp-bar'}>
      {indeterminate ? (
        <span className="imp-bar__sweep" />
      ) : (
        <span className="imp-bar__fill" style={{ transform: `translateX(${clamped - 100}%)` }} />
      )}
    </span>
  );
});
