import { memo, useCallback, useLayoutEffect, useRef } from 'react';
import { useVisibleInterval } from '../core/visibility';
import { clockText } from './scope';

export const WaitClock = memo(function WaitClock({
  since = 0,
  until,
  className,
}: {
  since?: number;
  until?: number;
  className?: string;
}) {
  const ref = useRef<HTMLSpanElement>(null);

  const paint = useCallback(() => {
    const node = ref.current;
    if (!node) return;
    node.textContent = clockText(until === undefined ? Date.now() - since : until - Date.now());
  }, [since, until]);

  useLayoutEffect(() => {
    paint();
  }, [paint]);

  useVisibleInterval(true, paint, 1000, true);

  return <span ref={ref} className={className} />;
});
