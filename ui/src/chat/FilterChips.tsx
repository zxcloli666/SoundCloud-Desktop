import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ListFilter } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { ArchiveIcon, UserPlusIcon } from '../ui';
import { ChipScroller } from './ChipScroller';
import { unreadLabel } from './format';

const KINDS: ReadonlyArray<{ id: ListFilter; label: MessageKey }> = [
  { id: 'all', label: 'chFilterAll' },
  { id: 'direct', label: 'chFilterDirect' },
  { id: 'groups', label: 'chFilterGroups' },
  { id: 'unread', label: 'chFilterUnread' },
];

export const FilterChips = memo(function FilterChips() {
  const t = useT();
  const filter = useSlice('ui.chat_list', (l) => l?.filter ?? 'all');
  const reqCount = useSlice('ui.chat_list', (l) => l?.requests.length ?? 0);
  const unread = useSlice('ui.chat_badge', (b) => b?.unread ?? 0);

  const pick = (next: ListFilter) => {
    void rpc('chat.set_filter', { filter: next }).catch(() => {});
  };
  const toggle = (id: ListFilter) => pick(filter === id ? 'all' : id);

  return (
    <div className="ch-filters">
      <ChipScroller active={filter}>
        {KINDS.map((item) => (
          <button
            key={item.id}
            type="button"
            data-ui="chat-filter"
            data-kind={item.id}
            aria-pressed={filter === item.id}
            onClick={() => pick(item.id)}
            className="ch-chip"
          >
            {t(item.label)}
            {item.id === 'unread' && unread > 0 && (
              <span className="ch-chip__cnt">{unreadLabel(unread)}</span>
            )}
          </button>
        ))}
      </ChipScroller>
      <button
        type="button"
        data-ui="chat-filter"
        data-kind="requests"
        title={t('chFilterRequests')}
        aria-label={t('chFilterRequests')}
        aria-pressed={filter === 'requests'}
        onClick={() => toggle('requests')}
        className="ch-chip"
      >
        <UserPlusIcon size={13} />
        {reqCount > 0 && (
          <span
            className={filter !== 'requests' ? 'ch-chip__cnt ch-chip__cnt--loud' : 'ch-chip__cnt'}
          >
            {unreadLabel(reqCount)}
          </span>
        )}
      </button>
      <button
        type="button"
        data-ui="chat-filter"
        data-kind="archived"
        title={t('chFilterArchived')}
        aria-label={t('chFilterArchived')}
        aria-pressed={filter === 'archived'}
        onClick={() => toggle('archived')}
        className="ch-chip"
      >
        <ArchiveIcon size={13} />
      </button>
    </div>
  );
});
