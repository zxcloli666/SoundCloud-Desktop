import { memo, useCallback, useEffect, useRef } from 'react';
import { useVisibleInterval } from '../core';

const RING = 2 * Math.PI * 15;

function mmss(secs: number): string {
  return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, '0')}`;
}

function secondsLeft(until: number): number {
  return Math.max(0, Math.floor(until - Date.now() / 1000));
}

export const TimeRing = memo(function TimeRing({ until }: { until: number }) {
  const startRef = useRef<{ until: number; start: number }>({
    until,
    start: Math.floor(Date.now() / 1000),
  });
  if (startRef.current.until !== until) {
    startRef.current = { until, start: Math.floor(Date.now() / 1000) };
  }
  const arcRef = useRef<SVGCircleElement>(null);
  const textRef = useRef<HTMLSpanElement>(null);

  const paint = useCallback(() => {
    const left = secondsLeft(until);
    const total = Math.max(1, until - startRef.current.start);
    const ratio = Math.min(1, left / total);
    if (arcRef.current) {
      arcRef.current.style.strokeDashoffset = String(RING * (1 - ratio));
    }
    if (textRef.current) {
      textRef.current.textContent = mmss(left);
    }
  }, [until]);

  useEffect(paint, [paint]);
  useVisibleInterval(until > 0, paint, 1_000);

  const initialLeft = secondsLeft(until);
  const initialTotal = Math.max(1, until - startRef.current.start);
  const initialRatio = Math.min(1, initialLeft / initialTotal);

  return (
    <span data-ui="star-timer" className="sp-timer sp-tabular">
      <svg width="20" height="20" viewBox="0 0 36 36" className="sp-timer__svg" aria-hidden="true">
        <circle
          cx="18"
          cy="18"
          r="15"
          fill="none"
          stroke="rgb(var(--ink) / 0.12)"
          strokeWidth="4"
        />
        <circle
          ref={arcRef}
          cx="18"
          cy="18"
          r="15"
          fill="none"
          stroke="var(--color-accent)"
          strokeWidth="4"
          strokeLinecap="round"
          strokeDasharray={RING}
          strokeDashoffset={RING * (1 - initialRatio)}
          className="sp-timer__arc"
        />
      </svg>
      <span ref={textRef}>{mmss(initialLeft)}</span>
    </span>
  );
});
