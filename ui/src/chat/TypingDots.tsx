import { memo } from 'react';
import { usePageVisible, useSlice } from '../core';

const BARS = [0, 140, 280] as const;
const RESTING = [0.55, 1, 0.7] as const;

export const TypingDots = memo(function TypingDots() {
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const animate = visible && perf !== 'light';

  return (
    <span aria-hidden="true" className="ch-dots">
      {BARS.map((delay, index) => (
        <i
          key={delay}
          className="ch-dots__bar"
          style={{
            transform: animate ? undefined : `scaleY(${RESTING[index]})`,
            animation: animate ? `chat-eq 900ms ${delay}ms ease-in-out infinite` : undefined,
          }}
        />
      ))}
    </span>
  );
});
