import { memo } from 'react';
import './Switch.css';

export type SwitchProps = {
  checked: boolean;
  onChange: (next: boolean) => void;
  disabled?: boolean;
  label?: string;
  className?: string;
};

export const Switch = memo(function Switch({
  checked,
  onChange,
  disabled = false,
  label,
  className,
}: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      data-ui="switch"
      data-state={checked ? 'checked' : 'unchecked'}
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={className ? `ui-switch ${className}` : 'ui-switch'}
    >
      <span className="ui-switch__thumb" aria-hidden="true" />
    </button>
  );
});
