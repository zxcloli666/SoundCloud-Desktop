import { memo } from 'react';
import { Slider } from '../../ui';

type WaveSliderProps = {
  leftLabel: string;
  rightLabel: string;
  valueLabel: string;
  valuePct: number;
  ariaLabel?: string;
  formatTip: (pct: number) => string;
  onChangePct: (pct: number) => void;
  onReset: () => void;
};

export const WaveSlider = memo(function WaveSlider({
  leftLabel,
  rightLabel,
  valueLabel,
  valuePct,
  ariaLabel,
  formatTip,
  onChangePct,
  onReset,
}: WaveSliderProps) {
  return (
    <div className="wc-slider-block">
      <div className="wc-slider-head">
        <span className="wc-slider-end">{leftLabel}</span>
        <span className="wc-slider-val">{valueLabel}</span>
        <span className="wc-slider-end">{rightLabel}</span>
      </div>
      <Slider
        value={valuePct}
        min={0}
        max={100}
        step={5}
        snapPoints={[50]}
        snapRadius={4}
        ariaLabel={ariaLabel ?? `${leftLabel} / ${rightLabel}`}
        formatTip={formatTip}
        onChange={onChangePct}
        onDoubleClick={onReset}
      />
    </div>
  );
});
