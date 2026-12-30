import { memo, type ReactNode } from 'react';
import type { Language } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { CloseIcon } from './Icons';

export function formatExportSkipped(
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  lang: Language,
  count: number,
): string {
  if (lang === 'ru' || lang === 'uk') {
    const mod10 = count % 10;
    const mod100 = count % 100;
    if (mod10 === 1 && mod100 !== 11) {
      return t('saveExportSkippedOne', { count });
    }
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) {
      return t('saveExportSkippedFew', { count });
    }
    return t('saveExportSkippedOther', { count });
  }
  if (lang === 'zh') {
    return t('saveExportSkippedOther', { count });
  }
  if (count === 1) {
    return t('saveExportSkippedOne', { count });
  }
  return t('saveExportSkippedOther', { count });
}

export const ProgressRing = memo(function ProgressRing({
  value,
  size,
}: {
  value: number;
  size: number;
}) {
  const stroke = 2.5;
  const r = (size - stroke) / 2;
  const circ = 2 * Math.PI * r;
  const offset = circ * (1 - Math.min(1, Math.max(0, value)));
  return (
    <svg
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      className="ui-save-ring"
      aria-hidden="true"
    >
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="currentColor"
        strokeOpacity="0.18"
        strokeWidth={stroke}
      />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="currentColor"
        strokeWidth={stroke}
        strokeDasharray={circ}
        strokeDashoffset={offset}
        strokeLinecap="round"
        transform={`rotate(-90 ${size / 2} ${size / 2})`}
      />
    </svg>
  );
});

export const ActionTile = memo(function ActionTile({
  icon,
  title,
  subtitle,
  badge,
  hint,
  footnote,
  accent = false,
  disabled = false,
  onClick,
}: {
  icon: ReactNode;
  title: string;
  subtitle: string;
  badge?: string;
  hint?: string;
  footnote?: ReactNode;
  accent?: boolean;
  disabled?: boolean;
  onClick: () => void;
}) {
  return (
    <button type="button" disabled={disabled} onClick={onClick} className="ui-save-tile">
      <span className={accent ? 'ui-save-tile__ic is-accent' : 'ui-save-tile__ic'}>{icon}</span>
      <span className="ui-save-tile__info">
        <span className="ui-save-tile__top">
          <span className="ui-save-tile__title">{title}</span>
          {badge && <span className="ui-save-tile__badge">{badge}</span>}
        </span>
        <span className="ui-save-tile__sub">{subtitle}</span>
        {footnote && <span className="ui-save-tile__foot">{footnote}</span>}
        {hint && <span className="ui-save-tile__hint">{hint}</span>}
      </span>
    </button>
  );
});

export const ProgressCard = memo(function ProgressCard({
  label,
  done,
  total,
  failed,
  skipped = 0,
  onCancel,
}: {
  label: string;
  done: number;
  total: number;
  failed: number;
  skipped?: number;
  onCancel?: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const pct = total > 0 ? Math.min(1, done / total) : 0;
  return (
    <div className="ui-save-prog">
      <span className="ui-save-prog__fill" style={{ transform: `scaleX(${pct})` }} />
      <div className="ui-save-prog__body">
        <span className="ui-save-spin" aria-hidden="true" />
        <div className="ui-save-prog__text">
          <div className="ui-save-prog__label">{label}</div>
          {failed > 0 && (
            <div className="ui-save-prog__fail">{t('offlineFailedCount', { count: failed })}</div>
          )}
          {skipped > 0 && (
            <div className="ui-save-prog__skip">{formatExportSkipped(t, lang, skipped)}</div>
          )}
        </div>
        {total > 0 && (
          <span className="ui-save-prog__nums">
            {done} / {total}
          </span>
        )}
        {onCancel && (
          <button
            type="button"
            className="ui-save-prog__cancel"
            onClick={onCancel}
            title={t('cancel')}
            aria-label={t('cancel')}
          >
            <CloseIcon size={11} />
          </button>
        )}
      </div>
    </div>
  );
});
