import { memo, useCallback, useEffect, useRef } from 'react';
import { useVisibleInterval } from '../core';
import { ClockIcon } from '../ui';
import { formatPromoCountdown } from './schedule';

const DAY_MS = 86_400_000;

export function SnowflakeMark() {
  return (
    <svg
      width="13"
      height="13"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <path d="M8 1.5v13M1.5 8h13M3.4 3.4l9.2 9.2M12.6 3.4l-9.2 9.2" />
    </svg>
  );
}

export function GiftMark() {
  return (
    <svg
      width="15"
      height="15"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <rect x="3" y="8" width="18" height="4" rx="1" />
      <path d="M12 8v13" />
      <path d="M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7" />
      <path d="M7.5 8a2.5 2.5 0 0 1 0-5A4.8 8 0 0 1 12 8a4.8 8 0 0 1 4.5-5 2.5 2.5 0 0 1 0 5" />
    </svg>
  );
}

export const ShowcaseTimer = memo(function ShowcaseTimer({
  endsAt,
  lang,
}: {
  endsAt: number;
  lang: string;
}) {
  const textRef = useRef<HTMLSpanElement | null>(null);
  const renderText = useCallback(
    (nowMs: number) => formatPromoCountdown(endsAt, nowMs, lang),
    [endsAt, lang],
  );
  const tick = useCallback(() => {
    if (textRef.current) textRef.current.textContent = renderText(Date.now());
  }, [renderText]);

  useEffect(tick, [tick]);

  const initial = renderText(Date.now());
  const lastDay = endsAt * 1000 - Date.now() < DAY_MS;
  useVisibleInterval(initial.length > 0, tick, lastDay ? 1_000 : 60_000);

  if (!initial) return null;

  return (
    <span className="ps-timer" data-ui="promo-showcase-timer">
      <ClockIcon size={12} />
      <span ref={textRef}>{initial}</span>
    </span>
  );
});
