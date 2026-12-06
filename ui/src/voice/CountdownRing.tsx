import { type CSSProperties, memo, type ReactNode } from 'react';
import './voice.css';

const R = 9;
const LEN = 2 * Math.PI * R;

export const CountdownRing = memo(function CountdownRing({
  ms,
  size,
  paused,
  children,
}: {
  ms: number;
  size: number;
  paused?: boolean;
  children: ReactNode;
}) {
  const ringStyle: CSSProperties = {
    animation: `vx-countdown ${ms}ms linear forwards`,
    animationPlayState: paused ? 'paused' : undefined,
    ['--len' as string]: `${LEN}`,
  };

  return (
    <span className="vx-countdown" style={{ width: size, height: size }}>
      <svg viewBox="0 0 22 22" aria-hidden="true" className="vx-countdown__svg">
        <circle cx="11" cy="11" r={R} fill="none" strokeWidth="2" className="vx-countdown__track" />
        <circle
          cx="11"
          cy="11"
          r={R}
          fill="none"
          strokeWidth="2"
          strokeDasharray={LEN}
          className="vx-countdown__prog vx-ring"
          style={ringStyle}
        />
      </svg>
      <span className="vx-countdown__inner">{children}</span>
    </span>
  );
});
