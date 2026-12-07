import { memo } from 'react';
import './VideoSlot.css';

const STROKE = 2;

export const VideoLoadRing = memo(function VideoLoadRing({ size }: { size: number }) {
  const r = (size - STROKE) / 2;
  const c = 2 * Math.PI * r;
  const arc = c * 0.28;
  return (
    <svg
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      className="ui-vload__ring"
      aria-hidden="true"
    >
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="rgb(255 255 255 / 0.16)"
        strokeWidth={STROKE}
      />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="currentColor"
        strokeWidth={STROKE}
        strokeLinecap="round"
        strokeDasharray={`${arc} ${c}`}
      />
    </svg>
  );
});
