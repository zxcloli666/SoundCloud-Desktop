import { memo, useCallback, useEffect, useRef } from 'react';
import { useVisibleInterval } from '../core';
import type { PayOfferView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { formatPayText } from '../star-moments/payText';
import { passDate } from './format';
import './star-offer.css';

const DAY_MS = 86_400_000;

function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function offerShare(endsAt: number | null, windowSecs: number, nowMs: number): number {
  const remainSecs = endsAt !== null ? Math.max(0, endsAt - nowMs / 1000) : windowSecs;
  return windowSecs > 0 ? Math.min(1, Math.max(0, remainSecs / windowSecs)) : 1;
}

export const OfferProof = memo(function OfferProof({ offer }: { offer: PayOfferView }) {
  const t = useT();
  if (!offer.proof) return null;
  return <>{formatPayText(offer.proof, t)}</>;
});

export const OfferHeadline = memo(function OfferHeadline({
  offer,
  size = 'lg',
}: {
  offer: PayOfferView;
  size?: 'md' | 'lg';
}) {
  const t = useT();
  return (
    <span className={size === 'lg' ? 'sp-offer-hl sp-offer-hl--lg' : 'sp-offer-hl sp-offer-hl--md'}>
      <span className="sp-offer-hl__main">{formatPayText(offer.headline, t)}</span>
      {offer.list_price && <s className="sp-offer-hl__was">{offer.list_price}</s>}
    </span>
  );
});

export const OfferRenews = memo(function OfferRenews({ offer }: { offer: PayOfferView }) {
  const t = useT();
  if (!offer.renews) return null;
  return <>{formatPayText(offer.renews, t)}</>;
});

export const OfferTimer = memo(function OfferTimer({
  endsAt,
  fallback,
  className,
}: {
  endsAt: number | null;
  fallback?: string;
  className?: string;
}) {
  const t = useT();
  const textRef = useRef<HTMLSpanElement>(null);

  const renderText = useCallback(
    (nowMs: number) => {
      if (endsAt === null) return fallback ?? '';
      const leftMs = endsAt * 1000 - nowMs;
      return leftMs < DAY_MS
        ? t('starOfferLeft', { time: formatClock(leftMs) })
        : t('starOfferUntil', { date: passDate(endsAt) });
    },
    [endsAt, fallback, t],
  );

  const tick = useCallback(() => {
    if (textRef.current) textRef.current.textContent = renderText(Date.now());
  }, [renderText]);

  useEffect(tick, [tick]);

  const lastDay = endsAt !== null && endsAt * 1000 - Date.now() < DAY_MS;
  useVisibleInterval(endsAt !== null, tick, lastDay ? 1_000 : 60_000);

  if (endsAt === null && !fallback) return null;

  return (
    <span ref={textRef} className={className ? `sp-tabular ${className}` : 'sp-tabular'}>
      {renderText(Date.now())}
    </span>
  );
});

export const OfferBar = memo(function OfferBar({
  endsAt,
  windowSecs,
  className = 'sp-offer-bar',
  fillClassName = 'sp-offer-bar__fill',
}: {
  endsAt: number | null;
  windowSecs: number;
  className?: string;
  fillClassName?: string;
}) {
  const fillRef = useRef<HTMLSpanElement>(null);

  const tick = useCallback(() => {
    if (!fillRef.current) return;
    fillRef.current.style.transform = `scaleX(${offerShare(endsAt, windowSecs, Date.now())})`;
  }, [endsAt, windowSecs]);

  useEffect(tick, [tick]);

  const lastDay = endsAt !== null && endsAt * 1000 - Date.now() < DAY_MS;
  useVisibleInterval(endsAt !== null, tick, lastDay ? 1_000 : 60_000);

  return (
    <span className={className}>
      <span
        ref={fillRef}
        className={fillClassName}
        style={{ transform: `scaleX(${offerShare(endsAt, windowSecs, Date.now())})` }}
      />
    </span>
  );
});
