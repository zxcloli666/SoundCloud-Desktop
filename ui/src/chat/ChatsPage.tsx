import { memo, type ReactNode, useCallback, useEffect } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { navigate } from '../router';
import { ChatGate } from './ChatGate';
import { ChatsGlow } from './ChatsGlow';
import { ConversationList } from './ConversationList';
import { EmptyThread } from './EmptyThread';
import { UploadTray } from './media/UploadTray';
import { NewsThread } from './NewsThread';
import { chatPath, DOCK_ROOM, NEWS_ID } from './openChat';
import { ThreadSlot } from './ThreadSlot';
import './chat-shell.css';
import './chat-dock.css';
import './chat-list.css';
import './chat-rows.css';
import './chat-thread.css';
import './chat-timeline.css';
import './chat-thread-states.css';
import './chat-bubbles.css';
import './chat-reactions.css';
import './chat-composer.css';
import './chat-embeds.css';
import './chat-room-embed.css';
import './chat-info.css';
import './chat-share.css';
import './chat-modals.css';
import './chat-gate.css';
import './chat-devices.css';
import './chat-toasts.css';
import './chat-media.css';
import './chat-upload.css';
import './chat-tray.css';
import './chat-lightbox.css';
import './chat-gallery.css';
import './backdrop/styles';
import './room/styles';
import './storage/chat-storage-overlays.css';

function Panel({ className, children }: { className: string; children: ReactNode }) {
  return (
    <section className={`ch-panel ${className}`}>
      <div aria-hidden="true" className="ch-panel__bg" />
      <div className="ch-panel__inner">{children}</div>
    </section>
  );
}

export const ChatsPage = memo(function ChatsPage({ selectedId }: { selectedId?: string }) {
  const selected = selectedId ?? null;
  const gate = useSlice('ui.chat_shell', (s) => s?.gate ?? 'loading');
  const newsVisible = useSlice('ui.chat_list', (l) => l?.news_visible ?? false);
  const roomCode = useSlice('ui.chat_shell', (s) => s?.room_code ?? null);
  const roomConvId = useSlice('ui.chat_shell', (s) => s?.room_conv_id ?? null);

  const isNews = selected === NEWS_ID;
  const isRoom = roomCode !== null && (selected === DOCK_ROOM || selected === roomConvId);
  const serverOpen = gate === 'open';

  const open = useCallback((convId: string) => navigate(chatPath(convId)), []);
  const openRoom = useCallback(() => navigate(chatPath(DOCK_ROOM)), []);
  const goList = useCallback(() => navigate('/chats'), []);

  useEffect(() => {
    if (selected === DOCK_ROOM && roomCode === null) {
      navigate('/chats', true);
    }
  }, [selected, roomCode]);

  const showTwoColumns = serverOpen || newsVisible;

  let thread: ReactNode = <EmptyThread />;
  if (isNews) {
    thread = <NewsThread onBack={goList} />;
  } else if (isRoom) {
    thread = <ThreadSlot conversationId={roomConvId} variant="page" onBack={goList} isRoom />;
  } else if (selected && selected !== DOCK_ROOM && serverOpen) {
    thread = <ThreadSlot key={selected} conversationId={selected} variant="page" onBack={goList} />;
  } else if (!serverOpen) {
    thread = <ChatGate>{<EmptyThread />}</ChatGate>;
  }

  return (
    <ProfileScope id="chat-page">
      <div data-ui="chat-page" className="ch-page">
        <ChatsGlow />
        <div className="ch-page__wrap">
          {showTwoColumns ? (
            <div className="ch-page__cols">
              <Panel className={selected ? 'ch-panel--list is-hidden-narrow' : 'ch-panel--list'}>
                <ConversationList
                  variant="page"
                  selectedId={selected}
                  roomSelected={isRoom}
                  onOpen={open}
                  onOpenRoom={openRoom}
                  showNews={newsVisible}
                  serverReady={serverOpen}
                />
                {!selected && <UploadTray place="dock" />}
              </Panel>
              <Panel
                className={selected ? 'ch-panel--thread' : 'ch-panel--thread is-hidden-narrow'}
              >
                {thread}
              </Panel>
            </div>
          ) : (
            <ChatGate>{null}</ChatGate>
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
