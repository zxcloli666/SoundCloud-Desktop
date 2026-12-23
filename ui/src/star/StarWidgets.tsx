import { memo, type ReactNode, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PayMethodId } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { CheckIcon, CopyIcon } from '../ui';
import { methodBodyKey, methodTitleKey, siteLegalUrl } from './format';
import { MethodGlyph } from './MethodGlyph';
import { StarBtn } from './StarPrimitives';

export const StarOrb = memo(function StarOrb({
  tone,
  children,
}: {
  tone: 'wait' | 'bad' | 'ok';
  children: ReactNode;
}) {
  const perf = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');
  const pulse = perf === 'beauty' && tone === 'wait';
  return (
    <span className={`sp-orb sp-orb--${tone}`}>
      <span className={pulse ? 'sp-orb__halo star-pulse' : 'sp-orb__halo'} />
      <span className="sp-orb__core">{children}</span>
    </span>
  );
});

export const PaidMark = memo(function PaidMark({ size = 56 }: { size?: number }) {
  return (
    <span className="sp-paid-mark star-pop" style={{ width: size, height: size }}>
      <CheckIcon size={Math.round(size / 2)} />
    </span>
  );
});

export const StarDone = memo(function StarDone({ children }: { children: ReactNode }) {
  return (
    <div className="sp-done">
      <PaidMark size={34} />
      <span className="sp-done__text">{children}</span>
    </div>
  );
});

export const CodeChip = memo(function CodeChip({
  code,
  big = false,
}: {
  code: string;
  big?: boolean;
}) {
  return <span className={big ? 'sp-code-chip sp-code-chip--big' : 'sp-code-chip'}>{code}</span>;
});

export const CopyBtn = memo(function CopyBtn({
  text,
  label,
  tone = 'primary',
  size = 'md',
}: {
  text: string;
  label: string;
  tone?: 'primary' | 'ghost';
  size?: 'sm' | 'md';
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const id = window.setTimeout(() => setCopied(false), 1800);
    return () => window.clearTimeout(id);
  }, [copied]);

  return (
    <StarBtn
      tone={tone}
      size={size}
      onClick={() => {
        void navigator.clipboard
          ?.writeText(text)
          .then(() => setCopied(true))
          .catch(() => {});
      }}
    >
      {copied ? <CheckIcon size={14} /> : <CopyIcon size={14} />}
      {copied ? t('spGiftCopied') : label}
    </StarBtn>
  );
});

export const SeatDots = memo(function SeatDots({ used, total }: { used: number; total: number }) {
  return (
    <span className="sp-seat-dots">
      {Array.from({ length: total }, (_, i) => (
        <span key={i} className={i < used ? 'sp-seat-dot is-used' : 'sp-seat-dot'} />
      ))}
    </span>
  );
});

export const MethodBadge = memo(function MethodBadge({
  kind,
  linked = false,
  size = 36,
}: {
  kind: PayMethodId;
  linked?: boolean;
  size?: number;
}) {
  return (
    <span data-scheme="dark" className="sp-method-badge" style={{ width: size, height: size }}>
      <MethodGlyph kind={kind} linked={linked} />
    </span>
  );
});

export const MethodChoice = memo(function MethodChoice({
  id,
  on,
  onPick,
  price,
}: {
  id: PayMethodId;
  on: boolean;
  onPick: (id: PayMethodId) => void;
  price?: string | null;
}) {
  const t = useT();
  return (
    <button
      type="button"
      aria-pressed={on}
      data-method={id}
      onClick={() => onPick(id)}
      className={on ? 'sp-method-choice is-on' : 'sp-method-choice'}
    >
      <MethodBadge kind={id} />
      <span className="sp-method-choice__copy">
        <span className="sp-method-choice__title">{t(methodTitleKey(id))}</span>
        <span className="sp-method-choice__body">{t(methodBodyKey(id))}</span>
      </span>
      {price && <span className="sp-method-choice__price">{price}</span>}
      <span className={on ? 'sp-radio is-on' : 'sp-radio'}>{on && <CheckIcon size={11} />}</span>
    </button>
  );
});

export const PageLink = memo(function PageLink({
  page,
  children,
}: {
  page: 'offer' | 'refund';
  children: ReactNode;
}) {
  const lang = useLang();
  return (
    <button
      type="button"
      className="sp-inline-link"
      onClick={() => void rpc('opener.open_url', { url: siteLegalUrl(page, lang) }).catch(() => {})}
    >
      {children}
    </button>
  );
});

export const LegalNote = memo(function LegalNote() {
  const t = useT();
  const raw = t('spLegal');
  const parts = raw.split(/(<offer>.*?<\/offer>|<refund>.*?<\/refund>)/g);
  return (
    <p className="sp-legal">
      {parts.map((part, i) => {
        if (part.startsWith('<offer>') && part.endsWith('</offer>')) {
          return (
            <PageLink key={i} page="offer">
              {part.slice(7, -8)}
            </PageLink>
          );
        }
        if (part.startsWith('<refund>') && part.endsWith('</refund>')) {
          return (
            <PageLink key={i} page="refund">
              {part.slice(8, -9)}
            </PageLink>
          );
        }
        return <span key={i}>{part}</span>;
      })}
    </p>
  );
});
