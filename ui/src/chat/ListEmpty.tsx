import { memo } from 'react';
import { rpc } from '../core';
import type { ListFilter } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  ArchiveIcon,
  Button,
  ChatsIcon,
  CheckCheckIcon,
  RefreshIcon,
  SearchIcon,
  Skeleton,
  UserIcon,
  UserPlusIcon,
  UsersIcon,
} from '../ui';

const EMPTY_KEY: Record<ListFilter | 'search', MessageKey> = {
  all: 'chEmptyAll',
  direct: 'chEmptyDirect',
  groups: 'chEmptyGroups',
  unread: 'chEmptyUnread',
  requests: 'chEmptyRequests',
  archived: 'chEmptyArchived',
  search: 'chEmptySearch',
};

function iconFor(kind: ListFilter | 'search') {
  switch (kind) {
    case 'direct':
      return <UserIcon size={22} />;
    case 'groups':
      return <UsersIcon size={22} />;
    case 'unread':
      return <CheckCheckIcon size={22} />;
    case 'requests':
      return <UserPlusIcon size={22} />;
    case 'archived':
      return <ArchiveIcon size={22} />;
    case 'search':
      return <SearchIcon size={22} />;
    default:
      return <ChatsIcon size={22} />;
  }
}

export const ListSkeleton = memo(function ListSkeleton({ rows = 7 }: { rows?: number }) {
  return (
    <div className="ch-skel-list">
      {Array.from({ length: rows }, (_, i) => (
        <div key={i} className="ch-skel-row">
          <Skeleton circle width={44} height={44} />
          <div className="ch-skel-lines">
            <Skeleton width="42%" height={12} />
            <Skeleton width="78%" height={10} />
          </div>
        </div>
      ))}
    </div>
  );
});

export const ListFailed = memo(function ListFailed({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  return (
    <div className="ch-empty">
      <p className="ch-empty__text">{t('chFailed')}</p>
      <Button variant="default" size="sm" icon={<RefreshIcon size={12} />} onClick={onRetry}>
        {t('chRetry')}
      </Button>
    </div>
  );
});

export const ListEmpty = memo(function ListEmpty({ kind }: { kind: ListFilter | 'search' }) {
  const t = useT();
  const offerNew = kind === 'all' || kind === 'direct' || kind === 'groups';

  return (
    <div className="ch-empty">
      <div className="ch-empty__ico">{iconFor(kind)}</div>
      <p className="ch-empty__text">{t(EMPTY_KEY[kind])}</p>
      {offerNew && (
        <button
          type="button"
          className="ch-accent-pill"
          onClick={() => void rpc('ui.chat_open_new').catch(() => {})}
        >
          {t('chNewChat')}
        </button>
      )}
    </div>
  );
});
