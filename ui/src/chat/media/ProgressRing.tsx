import { memo } from 'react';
import { useCalmMotion } from './mediaUtils';

export const ProgressRing = memo(function ProgressRing({
  fraction,
  size = 28,
  stroke = 2.5,
  waiting = false,
}: {
  fraction: number;
  size?: number;
  stroke?: number;
  waiting?: boolean;
}) {
  const calm = useCalmMotion();
  const radius = (size - stroke) / 2;
  const full = 2 * Math.PI * radius;
  const clamped = Math.min(1, Math.max(0, fraction));
  const shown = waiting ? 0.28 : clamped;

  return (
    <svg
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      aria-hidden="true"
      className={waiting && !calm ? 'ch-prog-ring is-spin' : 'ch-prog-ring'}
    >
      <circle
        cx={size / 2}
        cy={size / 2}
        r={radius}
        fill="none"
        stroke="currentColor"
        strokeOpacity={0.26}
        strokeWidth={stroke}
      />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={radius}
        fill="none"
        stroke="currentColor"
        strokeWidth={stroke}
        strokeLinecap="round"
        strokeDasharray={`${full * shown} ${full}`}
        className="ch-prog-ring__arc"
      />
    </svg>
  );
});
