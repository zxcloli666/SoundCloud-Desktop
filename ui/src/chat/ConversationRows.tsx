import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { VirtualList } from '../ui';
import { ConversationRow, ROW_HEIGHT, type RowMenuTrigger } from './ConversationRow';
import { ListEmpty, ListSkeleton } from './ListEmpty';
import { STAR_CHAT_ID } from './StarChatRow';

const EMPTY_IDS: ReadonlyArray<string> = [];

function sameIds(a: ReadonlyArray<string>, b: ReadonlyArray<string>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export const ConversationRows = memo(function ConversationRows({
  selectedId,
  hasPinnedStar = false,
  onOpen,
  onMenu,
}: {
  selectedId: string | null;
  hasPinnedStar?: boolean;
  onOpen: (convId: string) => void;
  onMenu: RowMenuTrigger;
}) {
  const rawIds = useSlice('ui.chat_list', (l) => l?.ids ?? EMPTY_IDS, sameIds);
  const ids = rawIds.filter((id) => id !== STAR_CHAT_ID);
  const loading = useSlice('ui.chat_list', (l) => l?.loading ?? false);
  const more = useSlice('ui.chat_list', (l) => l?.more ?? false);
  const filter = useSlice('ui.chat_list', (l) => l?.filter ?? 'all');

  const onNearEnd = useCallback(() => {
    if (more && !loading) {
      void rpc('chat.list_more').catch(() => {});
    }
  }, [more, loading]);

  const getKey = useCallback((id: string) => id, []);
  const renderRow = useCallback(
    (id: string) => (
      <ConversationRow id={id} selected={id === selectedId} onOpen={onOpen} onMenu={onMenu} />
    ),
    [selectedId, onOpen, onMenu],
  );

  if (ids.length === 0) {
    if (loading) return <ListSkeleton />;
    if (hasPinnedStar) return null;
    return <ListEmpty kind={filter} />;
  }

  return (
    <VirtualList
      items={ids}
      rowHeight={ROW_HEIGHT}
      overscan={8}
      initialCount={24}
      getKey={getKey}
      renderRow={renderRow}
      onNearEnd={onNearEnd}
      className="ch-vlist"
    />
  );
});
