import { type CSSProperties, memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice, useVisibleInterval } from '../core';
import type { PayPromo } from '../core/gen/rpc';
import { useLang } from '../i18n';
import { navigate } from '../router';
import { openStar } from '../star';
import { CloseIcon, SparklesIcon } from '../ui';
import { PROMO_CHROME } from './copy';
import { PromoCanvas } from './PromoCanvas';
import { GiftMark, ShowcaseTimer, SnowflakeMark } from './ShowcaseChrome';
import {
  dismissPromo,
  isPromoDismissed,
  parseRemotePromoList,
  pickPromoCopy,
  resolveActiveShowcase,
  resolvePromoLocale,
} from './schedule';
import type { PointerField, PromoAction, PromoShowcaseSpec } from './types';
import { StarBox3D } from './visuals/StarBox3D';
import './PromoShowcase.css';
import './PromoShowcaseThemes.css';
import './PromoShowcaseOverlay.css';

function sameLivePromo(a: PayPromo | null, b: PayPromo | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.id === b.id && a.starts_at === b.starts_at && a.ends_at === b.ends_at;
}

function runAction(action: PromoAction) {
  if (action.kind === 'star-box') {
    openStar({ tab: 'gift' });
    return;
  }
  if (action.kind === 'star-buy') {
    openStar({ intent: 'buy' });
    return;
  }
  navigate(action.route);
}

export const PromoShowcase = memo(function PromoShowcase({
  specOverride,
  mode = 'overlay',
  dockHidden = false,
}: {
  specOverride?: PromoShowcaseSpec;
  mode?: 'overlay' | 'inline';
  dockHidden?: boolean;
}) {
  const lang = useLang();
  const livePromo = useSlice('pay.chooser', (c) => c?.promo ?? null, sameLivePromo);
  const isStar = useSlice('pay.subscription', (s) => Boolean(s?.premium));

  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));
  const [dismissedId, setDismissedId] = useState<string | null>(null);
  const [remoteSpecs, setRemoteSpecs] = useState<PromoShowcaseSpec[]>([]);
  const [appVersion, setAppVersion] = useState('');
  const mountedRef = useRef(true);
  const remoteSeqRef = useRef(0);

  const loadRemote = useCallback(() => {
    const seq = ++remoteSeqRef.current;
    void rpc('promo.list')
      .then((res) => {
        if (!mountedRef.current || seq !== remoteSeqRef.current) return;
        setRemoteSpecs(parseRemotePromoList(res?.campaigns));
      })
      .catch(() => {});
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    if (!specOverride) {
      loadRemote();
      void rpc('app.info')
        .then((info) => {
          if (mountedRef.current && info?.version) setAppVersion(info.version);
        })
        .catch(() => {});
    }
    return () => {
      mountedRef.current = false;
    };
  }, [specOverride, loadRemote]);

  useVisibleInterval(!specOverride, () => setNowSec(Math.floor(Date.now() / 1000)), 60_000);
  useVisibleInterval(!specOverride, loadRemote, 15 * 60_000);

  const spec = useMemo(() => {
    if (specOverride) {
      return dismissedId === specOverride.id ? null : specOverride;
    }
    return resolveActiveShowcase({
      nowSec,
      remoteSpecs,
      livePromo,
      isStar,
      appVersion,
      isDismissed: (id) => id === dismissedId || isPromoDismissed(id),
    });
  }, [specOverride, nowSec, remoteSpecs, livePromo, isStar, appVersion, dismissedId]);

  const pointerRef = useRef<PointerField>({
    x: 0,
    y: 0,
    nx: 0,
    ny: 0,
    vx: 0,
    vy: 0,
    inside: false,
    boxHover: false,
  });
  const lastMoveRef = useRef({ x: 0, y: 0, t: 0 });

  const onPointerMove = useCallback((ev: React.PointerEvent<HTMLElement>) => {
    const rect = ev.currentTarget.getBoundingClientRect();
    const x = ev.clientX - rect.left;
    const y = ev.clientY - rect.top;
    const now = performance.now();
    const prev = lastMoveRef.current;
    const dt = prev.t > 0 ? Math.max(0.008, (now - prev.t) / 1000) : 0.016;
    const p = pointerRef.current;
    if (p.inside) {
      const rawVx = Math.max(-1400, Math.min(1400, (x - prev.x) / dt));
      const rawVy = Math.max(-1400, Math.min(1400, (y - prev.y) / dt));
      p.vx = p.vx * 0.45 + rawVx * 0.55;
      p.vy = p.vy * 0.45 + rawVy * 0.55;
    }
    p.x = x;
    p.y = y;
    p.nx = x / Math.max(1, rect.width) - 0.5;
    p.ny = y / Math.max(1, rect.height) - 0.5;
    p.inside = true;
    lastMoveRef.current = { x, y, t: now };
  }, []);

  const onPointerLeave = useCallback(() => {
    const p = pointerRef.current;
    p.inside = false;
    p.boxHover = false;
    lastMoveRef.current.t = 0;
  }, []);

  const handleDismiss = useCallback(() => {
    if (!spec) return;
    dismissPromo(spec.id);
    setDismissedId(spec.id);
  }, [spec]);

  if (!spec) return null;

  const locale = resolvePromoLocale(lang);
  const copy = pickPromoCopy(spec.copy, lang);
  const chrome = PROMO_CHROME[locale];
  const customStyle = {
    ...(spec.accent ? { '--ps-accent': spec.accent } : {}),
    ...(spec.bgFrom ? { '--ps-bg-from': spec.bgFrom } : {}),
    ...(spec.bgTo ? { '--ps-bg-to': spec.bgTo } : {}),
  } as CSSProperties;

  const banner = (
    <section
      data-ui="promo-showcase"
      data-promo-id={spec.id}
      data-promo-theme={spec.theme}
      data-promo-mode={mode}
      className="ps-banner"
      style={customStyle}
      onPointerMove={onPointerMove}
      onPointerLeave={onPointerLeave}
    >
      <div className="ps-aurora" aria-hidden="true" />
      <PromoCanvas effect={spec.effect} pointerRef={pointerRef} />

      <div className="ps-grid">
        <div className="ps-copy">
          <div className="ps-meta">
            {copy.badge && (
              <span className="ps-badge">
                {spec.effect.kind === 'snow' ? <SnowflakeMark /> : <SparklesIcon size={12} />}
                <span>{copy.badge}</span>
              </span>
            )}
            <ShowcaseTimer endsAt={spec.endsAt} lang={lang} />
          </div>

          <h2 className="ps-title">{copy.title}</h2>
          {copy.subtitle && <p className="ps-sub">{copy.subtitle}</p>}

          <div className="ps-actions">
            <button
              type="button"
              className="ps-btn ps-btn--primary"
              data-ui="promo-showcase-primary"
              onClick={() => runAction(spec.primaryAction)}
            >
              <GiftMark />
              <span>{copy.primaryCta}</span>
            </button>
            {spec.secondaryAction && copy.secondaryCta && (
              <button
                type="button"
                className="ps-btn ps-btn--secondary"
                data-ui="promo-showcase-secondary"
                onClick={() => runAction(spec.secondaryAction!)}
              >
                <SparklesIcon size={14} />
                <span>{copy.secondaryCta}</span>
              </button>
            )}
          </div>
        </div>

        {spec.visual.kind === 'star-box-3d' && (
          <div className="ps-visual">
            <StarBox3D
              boxTheme={spec.visual.boxTheme}
              interactive={spec.visual.interactive3d !== false}
              ariaLabel={chrome.boxLabel}
              pointerRef={pointerRef}
            />
          </div>
        )}
      </div>

      {spec.dismissible !== false && (
        <button
          type="button"
          className="ps-close"
          data-ui="promo-showcase-close"
          aria-label={chrome.close}
          onClick={handleDismiss}
        >
          <CloseIcon size={13} />
        </button>
      )}
    </section>
  );

  if (mode === 'inline') return banner;

  return (
    <div
      className="ps-overlay"
      data-ui="promo-showcase-overlay"
      data-dock-hidden={dockHidden ? '1' : undefined}
    >
      {banner}
    </div>
  );
});
