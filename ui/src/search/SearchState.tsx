import { memo } from 'react';
import type { Trouble } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { CloudOffIcon, Empty, RefreshIcon, Skeleton, SparklesIcon } from '../ui';
import './SearchState.css';

const ERROR_TEXT: Record<Trouble, { title: MessageKey; body?: MessageKey }> = {
  timeout: { title: 'searchErrTimeout' },
  busy: { title: 'searchErrBusy' },
  soundcloud: { title: 'searchScUnavailableTitle', body: 'searchScUnavailableBody' },
  sc_busy: { title: 'searchScBusyTitle', body: 'searchScBusyBody' },
  vibe: { title: 'searchVibeUnavailableTitle', body: 'searchVibeUnavailableBody' },
  offline: { title: 'searchErrOffline' },
  failed: { title: 'searchErrFailed' },
};

export const SearchError = memo(function SearchError({
  trouble,
  onRetry,
}: {
  trouble: Trouble;
  onRetry: () => void;
}) {
  const t = useT();
  const text = ERROR_TEXT[trouble] ?? ERROR_TEXT.failed;
  return (
    <div data-ui="error-state" className="sr-state-wrap">
      <Empty
        icon={trouble === 'vibe' ? <SparklesIcon size={24} /> : <CloudOffIcon size={24} />}
        title={t(text.title)}
        hint={text.body ? t(text.body) : undefined}
        actionLabel={t('retry')}
        actionIcon={<RefreshIcon size={14} />}
        onAction={onRetry}
      />
    </div>
  );
});

export const SectionError = memo(function SectionError({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  return (
    <div className="sr-sec-err">
      <span>{t('searchSectionError')}</span>
      <span aria-hidden="true">&middot;</span>
      <button type="button" className="sr-sec-err__btn" onClick={onRetry}>
        <RefreshIcon size={12} />
        <span>{t('retry')}</span>
      </button>
    </div>
  );
});

export const StripSkeleton = memo(function StripSkeleton() {
  return (
    <div className="sr-strip-sk" aria-hidden="true">
      {[0, 1, 2, 3, 4].map((i) => (
        <Skeleton key={i} width={132} height={44} radius={999} />
      ))}
    </div>
  );
});
