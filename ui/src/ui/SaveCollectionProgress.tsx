import { useT } from '../i18n';
import { CloseIcon } from './Icons';

export function ProgressRing({ value, size }: { value: number; size: number }) {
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
}

export function ProgressCard({
  label,
  done,
  total,
  failed,
  onCancel,
}: {
  label: string;
  done: number;
  total: number;
  failed: number;
  onCancel?: () => void;
}) {
  const t = useT();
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
}
