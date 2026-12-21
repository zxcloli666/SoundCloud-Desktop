import { memo, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { useSlice } from '../core';
import './DropOverlay.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const DropOverlay = memo(function DropOverlay({
  icon,
  title,
  hint,
  chip,
}: {
  icon: ReactNode;
  title: string;
  hint?: string;
  chip: string;
}) {
  const perf = useSlice('themes.look', (v) => v?.perf_mode ?? 'beauty');

  return createPortal(
    <div className={perf === 'light' ? 'imp-drop is-solid' : 'imp-drop'}>
      <div className="imp-drop__frame" aria-hidden="true" />
      <div className="imp-drop__body">
        <span className={perf === 'beauty' ? 'imp-drop__ico is-glow' : 'imp-drop__ico'}>
          {icon}
        </span>
        <div className="imp-drop__title">{title}</div>
        {hint && <div className="imp-drop__hint">{hint}</div>}
        <div className="imp-drop__chip">{chip}</div>
      </div>
    </div>,
    portalRoot(),
  );
});
