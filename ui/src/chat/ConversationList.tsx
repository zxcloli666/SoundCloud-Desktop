import { type MouseEvent, memo, useCallback, useState } from 'react';
import { useCapabilities, useSlice } from '../core';
import type { ChatConv } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { ConversationRows } from './ConversationRows';
import { FilterChips } from './FilterChips';
import { ListHeader } from './ListHeader';
import { NewsRow } from './NewsRow';
import { NEWS_ID } from './openChat';
import { PublicRow } from './PublicRow';
import { RequestsList } from './RequestsList';
import { RoomRow } from './RoomRow';
import { RowContextMenu, type RowMenuState } from './RowContextMenu';
import { SearchResults } from './SearchResults';
import { STAR_CHAT_ID, StarChatRow } from './StarChatRow';

export const ConversationList = memo(function ConversationList({
  variant,
  selectedId,
  roomSelected = false,
  onOpen,
  onOpenRoom,
  showNews = true,
  serverReady = true,
}: {
  variant: 'page' | 'dock';
  selectedId: string | null;
  roomSelected?: boolean;
  onOpen: (convId: string) => void;
  onOpenRoom: () => void;
  showNews?: boolean;
  serverReady?: boolean;
}) {
  const [searching, setSearching] = useState(false);
  const [menu, setMenu] = useState<RowMenuState | null>(null);
  const caps = useCapabilities();
  const filter = useSlice('ui.chat_list', (l) => l?.filter ?? 'all');
  const publicId = useSlice('ui.chat_list', (l) => l?.public_id ?? null);
  const starInList = useSlice('ui.chat_list', (l) => Boolean(l?.ids.includes(STAR_CHAT_ID)));
  const showStarRow =
    caps.payments &&
    serverReady &&
    !searching &&
    (filter === 'all' || ((filter === 'groups' || filter === 'unread') && starInList));

  const onMenu = useCallback(
    (event: Pick<MouseEvent, 'clientX' | 'clientY' | 'preventDefault'>, conv: ChatConv) => {
      event.preventDefault();
      setMenu({ conv, x: event.clientX, y: event.clientY });
    },
    [],
  );

  const closeMenu = useCallback(() => setMenu(null), []);
  const openNews = useCallback(() => onOpen(NEWS_ID), [onOpen]);

  return (
    <div data-ui="chat-list" className="ch-list">
      <ListHeader variant={variant} onSearchingChange={setSearching} serverReady={serverReady} />
      {!searching && serverReady && <FilterChips />}
      {!searching && showNews && filter === 'all' && (
        <NewsRow selected={selectedId === NEWS_ID} onOpen={openNews} />
      )}
      {serverReady && !searching && filter === 'all' && (
        <PublicRow
          publicId={publicId}
          selected={publicId !== null && selectedId === publicId}
          onOpen={onOpen}
        />
      )}
      {showStarRow && <StarChatRow selected={selectedId === STAR_CHAT_ID} onOpen={onOpen} />}
      {serverReady && !searching && filter === 'all' && (
        <RoomRow selected={roomSelected} onOpen={onOpenRoom} />
      )}
      {serverReady && (
        <ProfileScope id="chat-rows">
          {searching ? (
            <SearchResults onOpen={onOpen} />
          ) : filter === 'requests' ? (
            <RequestsList selectedId={selectedId} onOpen={onOpen} />
          ) : (
            <ConversationRows
              selectedId={selectedId}
              hasPinnedStar={showStarRow && filter !== 'all'}
              onOpen={onOpen}
              onMenu={onMenu}
            />
          )}
        </ProfileScope>
      )}
      <RowContextMenu state={menu} variant={variant} onClose={closeMenu} />
    </div>
  );
});
