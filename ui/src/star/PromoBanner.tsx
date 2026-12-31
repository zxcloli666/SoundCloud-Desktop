import { memo, useCallback, useEffect, useRef } from 'react';
import { useSlice, useVisibleInterval } from '../core';
import type { Language, PayLocalizedText, PayPromo } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { ClockIcon, SparklesIcon } from '../ui';
import { passDate } from './format';

const DAY_MS = 86_400_000;

function samePromo(a: PayPromo | null, b: PayPromo | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.id === b.id &&
    a.slug === b.slug &&
    a.theme === b.theme &&
    a.badge.ru === b.badge.ru &&
    a.badge.en === b.badge.en &&
    a.title.ru === b.title.ru &&
    a.title.en === b.title.en &&
    a.subtitle.ru === b.subtitle.ru &&
    a.subtitle.en === b.subtitle.en &&
    a.starts_at === b.starts_at &&
    a.ends_at === b.ends_at &&
    a.applies_to_gifts === b.applies_to_gifts &&
    a.applies_to_recurring === b.applies_to_recurring
  );
}

function pickLocalized(text: PayLocalizedText, lang: Language): string {
  const ru = text.ru.trim();
  const en = text.en.trim();
  if (lang === 'ru' || lang === 'uk') return ru || en;
  return en || ru;
}

function formatClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function SnowflakeIcon({ size = 12 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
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

const PromoTimer = memo(function PromoTimer({ endsAt }: { endsAt: number }) {
  const t = useT();
  const textRef = useRef<HTMLSpanElement>(null);

  const renderText = useCallback(
    (nowMs: number) => {
      const leftMs = endsAt * 1000 - nowMs;
      if (leftMs <= 0) return '';
      return leftMs < DAY_MS
        ? t('starOfferLeft', { time: formatClock(leftMs) })
        : t('starOfferUntil', { date: passDate(endsAt) });
    },
    [endsAt, t],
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
    <span className="sp-promo__timer sp-tabular" data-ui="star-promo-timer">
      <ClockIcon size={12} />
      <span ref={textRef}>{initial}</span>
    </span>
  );
});

export const PromoBanner = memo(function PromoBanner() {
  const lang = useLang();
  const promo = useSlice(
    'pay.chooser',
    (c) => {
      if (!c || c.offer_id != null || !c.promo) return null;
      if (c.receipt.is_gift && !c.promo.applies_to_gifts) return null;
      return c.promo;
    },
    samePromo,
  );
  if (!promo) return null;

  const badge = pickLocalized(promo.badge, lang);
  const title = pickLocalized(promo.title, lang);
  const subtitle = pickLocalized(promo.subtitle, lang);
  if (!badge && !title && !subtitle) return null;

  const theme = promo.theme.trim() || 'default';
  const showMetaRow = badge.length > 0 || promo.ends_at !== null;

  return (
    <section
      data-ui="star-promo"
      data-promo-theme={theme}
      data-promo-slug={promo.slug}
      className="sp-promo star-in"
    >
      {showMetaRow && (
        <div className="sp-promo__meta">
          {badge && (
            <span className="sp-promo__badge">
              {theme === 'newyear' ? <SnowflakeIcon size={12} /> : <SparklesIcon size={12} />}
              <span>{badge}</span>
            </span>
          )}
          {promo.ends_at !== null && <PromoTimer endsAt={promo.ends_at} />}
        </div>
      )}
      {title && <h2 className="sp-promo__title">{title}</h2>}
      {subtitle && <p className="sp-promo__sub">{subtitle}</p>}
    </section>
  );
});
