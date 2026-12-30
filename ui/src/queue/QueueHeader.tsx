import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { CloseIcon, ListXIcon } from '../ui';

const MINUTE = 60_000;

function formatQueueDuration(
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  ms: number,
): string {
  const minutes = Math.max(1, Math.round(ms / MINUTE));
  if (minutes < 60) return t('qMinutes', { count: minutes });
  return t('qHoursMinutes', { hours: Math.floor(minutes / 60), minutes: minutes % 60 });
}

const QueueTitle = memo(function QueueTitle() {
  const t = useT();
  const count = useSlice('ui.queue_head', (h) => h?.upcoming_count ?? 0);
  const ms = useSlice('ui.queue_head', (h) => h?.upcoming_duration_ms ?? 0);

  return (
    <span className="q-head__title-wrap">
      <h2 className="q-head__title">{t('queue')}</h2>
      {count > 0 && (
        <span className="q-head__summary" data-ui="queue-summary">
          {t('qSummary', { count, time: formatQueueDuration(t, ms) })}
        </span>
      )}
    </span>
  );
});

export const QueueHeader = memo(function QueueHeader({
  empty,
  onClose,
}: {
  empty: boolean;
  scrollRef?: unknown;
  sentinelRef?: unknown;
  onClose: () => void;
  onTop?: () => void;
}) {
  const t = useT();
  const hasTracks = useSlice('ui.queue_head', (h) => h?.has_tracks ?? false);
  void empty;

  return (
    <header className="q-head">
      <div className="q-head__slot">
        <div className="q-head__layer">
          <QueueTitle />
        </div>
      </div>
      <button
        type="button"
        data-ui="queue-clear"
        disabled={!hasTracks}
        aria-label={t('qClearQueue')}
        title={t('qClearQueue')}
        onClick={() => void rpc('ui.queue_clear').catch(() => {})}
        className="q-icon-btn"
      >
        <ListXIcon size={16} />
      </button>
      <button
        type="button"
        data-ui="queue-close"
        aria-label={t('close')}
        title={t('close')}
        onClick={onClose}
        className="q-icon-btn"
      >
        <CloseIcon size={15} />
      </button>
    </header>
  );
});
