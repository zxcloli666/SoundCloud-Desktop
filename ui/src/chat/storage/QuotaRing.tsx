import { memo, type ReactNode } from 'react';
import { useSlice } from '../../core';
import type { ChatRingTone } from '../../core/gen/rpc';
import { useCalmMotion } from '../media/mediaUtils';

function strokeColor(tone: ChatRingTone, heat: number): string {
  if (tone === 'bad') return 'rgb(239 68 68)';
  if (tone === 'warm') {
    const pct = Math.min(100, Math.max(0, heat));
    return `color-mix(in oklch, rgb(245 158 11) ${pct}%, rgb(52 211 153))`;
  }
  return 'rgb(52 211 153)';
}

export const QuotaRing = memo(function QuotaRing({
  shareMilli,
  tone,
  heat,
  size,
  stroke = 6,
  ariaValueText,
  children,
}: {
  shareMilli: number;
  tone: ChatRingTone;
  heat: number;
  size: number;
  stroke?: number;
  ariaValueText?: string;
  children?: ReactNode;
}) {
  const calm = useCalmMotion();
  const glow = useSlice('ui.perf', (p) => p?.glow ?? true);
  const r = (size - stroke) / 2;
  const c = 2 * Math.PI * r;
  const ratio = Math.min(1, Math.max(0, shareMilli / 1000));
  const color = strokeColor(tone, heat);

  return (
    <div
      data-ui="chat-quota-ring"
      data-tone={tone}
      role={ariaValueText ? 'progressbar' : undefined}
      aria-valuenow={ariaValueText ? Math.round(ratio * 100) : undefined}
      aria-valuemin={ariaValueText ? 0 : undefined}
      aria-valuemax={ariaValueText ? 100 : undefined}
      aria-valuetext={ariaValueText}
      className="ch-qring"
      style={{ width: size, height: size }}
    >
      <svg
        width={size}
        height={size}
        viewBox={`0 0 ${size} ${size}`}
        aria-hidden="true"
        className="ch-qring__svg"
        style={
          glow && !calm && size >= 64
            ? { filter: `drop-shadow(0 0 10px color-mix(in srgb, ${color} 45%, transparent))` }
            : undefined
        }
      >
        <circle
          cx={size / 2}
          cy={size / 2}
          r={r}
          fill="none"
          stroke="rgb(var(--ink) / 0.12)"
          strokeWidth={stroke}
        />
        <circle
          cx={size / 2}
          cy={size / 2}
          r={r}
          fill="none"
          stroke={color}
          strokeWidth={stroke}
          strokeLinecap="round"
          strokeDasharray={`${c * ratio} ${c}`}
          className={calm ? 'ch-qring__arc is-calm' : 'ch-qring__arc'}
        />
      </svg>
      {children && <div className="ch-qring__center">{children}</div>}
    </div>
  );
});
