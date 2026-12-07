import { memo } from 'react';
import './CoverFade.css';

export type CoverFadeProps = {
  value: number;
  onChange: (value: number) => void;
  label: string;
  dataUi: string;
  className?: string;
};

export const CoverFade = memo(function CoverFade({
  value,
  onChange,
  label,
  dataUi,
  className,
}: CoverFadeProps) {
  return (
    <div
      data-ui={dataUi}
      data-scheme="dark"
      className={className ? `ui-cover-fade ${className}` : 'ui-cover-fade'}
    >
      <input
        type="range"
        min={0}
        max={1}
        step={0.05}
        value={value}
        aria-label={label}
        onChange={(e) => onChange(Number(e.target.value))}
        className="ui-cover-fade__range"
      />
    </div>
  );
});
