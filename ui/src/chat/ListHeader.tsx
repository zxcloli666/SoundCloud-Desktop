import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CloseIcon, ImageIcon, PlusIcon, SearchIcon } from '../ui';
import { QuotaRing } from './storage/QuotaRing';

const SEARCH_MIN = 2;

const StorageButton = memo(function StorageButton({ big }: { big: boolean }) {
  const t = useT();
  const ready = useSlice('ui.chat_shell', (s) => s?.phase === 'ready');
  const meter = useSlice('ui.chat_storage_meter', (m) => m);
  if (!ready || !meter?.enabled) return null;

  const label = t('chStorageTitle');
  return (
    <button
      type="button"
      data-ui="chat-storage-button"
      data-full={meter.full ? '' : undefined}
      onClick={() => navigate('/chats/storage')}
      title={label}
      aria-label={label}
      className={big ? 'ch-storage-btn' : 'ch-storage-btn ch-storage-btn--sm'}
    >
      <QuotaRing
        shareMilli={meter.share_milli}
        tone={meter.ring_tone}
        heat={meter.ring_heat}
        size={big ? 26 : 22}
        stroke={2.2}
      />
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
