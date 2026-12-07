import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CloseIcon, ImageIcon, PlusIcon, SearchIcon } from '../ui';

const SEARCH_MIN = 2;

const QuotaRing = memo(function QuotaRing({
  used,
  quota,
  size,
}: {
  used: number;
  quota: number;
  size: number;
}) {
  const stroke = 2.2;
  const r = (size - stroke) / 2;
  const c = 2 * Math.PI * r;
  const ratio = quota > 0 ? Math.min(1, Math.max(0, used / quota)) : 0;

  return (
    <svg
      data-ui="chat-quota-ring"
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      style={{ transform: 'rotate(-90deg)' }}
      aria-hidden="true"
    >
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="rgb(var(--ink) / 0.14)"
        strokeWidth={stroke}
      />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="currentColor"
        strokeWidth={stroke}
        strokeLinecap="round"
        strokeDasharray={`${c * ratio} ${c}`}
      />
    </svg>
  );
});

const StorageButton = memo(function StorageButton({ big }: { big: boolean }) {
  const t = useT();
  const ready = useSlice('ui.chat_shell', (s) => s?.phase === 'ready');
  const mediaEnabled = useSlice('ui.chat_shell', (s) => s?.mediaEnabled ?? false);
  const used = useSlice('ui.chat_shell', (s) => s?.storageUsed ?? 0);
  const quota = useSlice('ui.chat_shell', (s) => s?.storageQuota ?? 0);
  const full = useSlice('ui.chat_shell', (s) => s?.storageFull ?? false);
  if (!ready || !mediaEnabled) return null;

  const label = t('chStorageTitle');
  return (
    <button
      type="button"
      data-ui="chat-storage-button"
      data-full={full ? '' : undefined}
      onClick={() => navigate('/chats/storage')}
      title={label}
      aria-label={label}
      className={big ? 'ch-storage-btn' : 'ch-storage-btn ch-storage-btn--sm'}
    >
      <QuotaRing used={used} quota={quota} size={big ? 26 : 22} />
      <ImageIcon size={big ? 11 : 10} className="ch-storage-btn__ico" />
    </button>
  );
});

const NewChatButton = memo(function NewChatButton({ big }: { big: boolean }) {
  const t = useT();
  return (
    <button
      type="button"
      onClick={() => void rpc('ui.chat_open_new').catch(() => {})}
      title={t('chNewChat')}
      aria-label={t('chNewChat')}
      className={big ? 'ch-new-btn' : 'ch-new-btn ch-new-btn--sm'}
    >
      <PlusIcon size={big ? 18 : 16} />
    </button>
  );
});

export const ListHeader = memo(function ListHeader({
  variant,
  onSearchingChange,
  serverReady = true,
}: {
  variant: 'page' | 'dock';
  onSearchingChange: (searching: boolean) => void;
  serverReady?: boolean;
}) {
  const t = useT();
  const [query, setQuery] = useState('');
  const page = variant === 'page';

  const onQuery = (next: string) => {
    setQuery(next);
    const active = next.trim().length >= SEARCH_MIN;
    onSearchingChange(active);
    void rpc('chat.search', { query: next, conv: null }).catch(() => {});
  };

  const search = (
    <label className="ch-search">
      <SearchIcon size={14} />
      <input
        value={query}
        onChange={(event) => onQuery(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && query) {
            event.stopPropagation();
            onQuery('');
          }
        }}
        placeholder={t('chSearch')}
        className="ch-search__input"
      />
      {query && (
        <button
          type="button"
          onClick={() => onQuery('')}
          aria-label={t('chClear')}
          className="ch-search__clear"
        >
          <CloseIcon size={11} />
        </button>
      )}
    </label>
  );

  if (!page) {
    return (
      <div className="ch-head ch-head--dock">
        {search}
        <StorageButton big={false} />
        <NewChatButton big={false} />
      </div>
    );
  }

  return (
    <div className="ch-head">
      <div className="ch-head__row">
        <h1 className="ch-head__title">{t('chTitle')}</h1>
        {serverReady && (
          <div className="ch-head__acts">
            <StorageButton big />
            <NewChatButton big />
          </div>
        )}
      </div>
      {serverReady && search}
    </div>
  );
});
