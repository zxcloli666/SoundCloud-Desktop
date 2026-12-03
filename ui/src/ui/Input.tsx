import { type InputHTMLAttributes, memo, type ReactNode } from 'react';
import { CloseIcon } from './Icons';
import './Input.css';

export type InputProps = Omit<InputHTMLAttributes<HTMLInputElement>, 'onChange'> & {
  value: string;
  onChange: (value: string) => void;
  icon?: ReactNode;
  onClear?: () => void;
  clearLabel?: string;
  dataUi?: string;
};

export const Input = memo(function Input({
  value,
  onChange,
  icon,
  onClear,
  clearLabel,
  dataUi,
  className,
  ...rest
}: InputProps) {
  const cls = ['ui-input', icon && 'has-icon', onClear && value && 'has-clear', className]
    .filter(Boolean)
    .join(' ');

  return (
    <div data-ui={dataUi} className={cls}>
      {icon && (
        <span className="ui-input__icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <input
        {...rest}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="ui-input__field"
      />
      {onClear && value && (
        <button
          type="button"
          onClick={onClear}
          aria-label={clearLabel}
          title={clearLabel}
          className="ui-input__clear"
        >
          <CloseIcon size={13} />
        </button>
      )}
    </div>
  );
});
