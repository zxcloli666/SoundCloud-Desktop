import { memo, useCallback, useLayoutEffect } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { navigate } from '../router';
import { BackdropDialogsHost } from './backdrop/BackdropDialogsHost';
import { ChatGate } from './ChatGate';
import { ChatToastHost } from './ChatToastHost';
import { ConversationList } from './ConversationList';
import { DeleteChatDialog } from './DeleteChatDialog';
import { DeviceAlertHost } from './DeviceAlertHost';
import { DockResizeHandle } from './DockResizeHandle';
import { DockTabs } from './DockTabs';
import { LightboxHost } from './media/Lightbox';
import { GateNoteHost } from './media/StarPreview';
import { UploadTray } from './media/UploadTray';
import { NewChatSheet } from './NewChatSheet';
import {
  chatPath,
  DOCK_DEFAULT,
  DOCK_LIST,
  DOCK_ROOM,
  type DockMode,
  NEWS_ID,
  useDockHotkey,
  useDockMode,
  useNotifyOpen,
  useRememberOutsidePath,
  useViewportWidth,
} from './openChat';
import { ReportSheet } from './ReportSheet';
import { SharePickerHost } from './share/SharePickerHost';
import { UndoToast } from './storage/UndoToast';
import { ThreadSlot } from './ThreadSlot';
import { ThreadModalsHost } from './thread/ThreadModalsHost';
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

const OVERLAY_GAP = 48;
const OVERLAY_EDGE = 8;

const DockList = memo(function DockList() {
  const onOpen = useCallback((convId: string) => {
    if (convId === NEWS_ID) {
      navigate(chatPath(NEWS_ID));
      return;
    }
    void rpc('chat.dock_show', { view: convId }).catch(() => {});
  }, []);
  const onOpenRoom = useCallback(() => {
    void rpc('chat.dock_show', { view: DOCK_ROOM }).catch(() => {});
  }, []);

  return (
    <>
      <ConversationList variant="dock" selectedId={null} onOpen={onOpen} onOpenRoom={onOpenRoom} />
      <UploadTray place="dock" />
    </>
  );
});

const DockBody = memo(function DockBody() {
  const active = useSlice('ui.chat_dock', (d) => d?.active ?? DOCK_LIST);
  const hasActiveTab = useSlice('ui.chat_dock', (d) =>
    Boolean(d && d.active !== DOCK_LIST && d.active !== DOCK_ROOM && d.tabs.includes(d.active)),
  );
  const roomCode = useSlice('ui.chat_shell', (s) => s?.room_code ?? null);
  const roomConvId = useSlice('ui.chat_shell', (s) => s?.room_conv_id ?? null);

  let content = <DockList />;
  if (active === DOCK_ROOM && roomCode) {
    content = <ThreadSlot conversationId={roomConvId} variant="dock" isRoom />;
  } else if (hasActiveTab) {
    content = <ThreadSlot key={active} conversationId={active} variant="dock" />;
  }

  return (
    <div className="ch-dock__body">
      <ChatGate>{content}</ChatGate>
    </div>
  );
});

const DockPanel = memo(function DockPanel({ mode }: { mode: Exclude<DockMode, 'hidden'> }) {
  const width = useSlice('ui.chat_dock', (d) => d?.dock_width ?? DOCK_DEFAULT);
  const vw = useViewportWidth();
  const overlay = mode === 'overlay';
  const chatDock = overlay ? 0 : width;
  const chatFloat = overlay
    ? Math.round(Math.min(width, Math.max(0, vw - OVERLAY_GAP))) + OVERLAY_EDGE
    : width;

  useLayoutEffect(() => {
    const root = document.documentElement.style;
    root.setProperty('--chat-dock', `${chatDock}px`);
    root.setProperty('--chat-float', `${chatFloat}px`);
    return () => {
      root.setProperty('--chat-dock', '0px');
      root.setProperty('--chat-float', '0px');
    };
  }, [chatDock, chatFloat]);

  const closeDock = () => void rpc('chat.dock_open', { open: false }).catch(() => {});

  return (
    <>
      {overlay && <div aria-hidden="true" onClick={closeDock} className="ch-dock-scrim" />}
      <aside
        data-ui="chat-dock"
        className={overlay ? 'ch-dock ch-dock--overlay' : 'ch-dock'}
        style={{
          width: overlay ? `min(${width}px, calc(100% - ${OVERLAY_GAP}px))` : width,
        }}
      >
        <div aria-hidden="true" className="ch-dock__frost" />
        <DockResizeHandle />
        <div className={overlay ? 'ch-dock__inner ch-dock__inner--overlay' : 'ch-dock__inner'}>
          <DockTabs />
          <DockBody />
        </div>
      </aside>
    </>
  );
});

const ChatHosts = memo(function ChatHosts() {
  useDockHotkey();
  useNotifyOpen();
  return (
    <>
      <ChatToastHost />
      <NewChatSheet />
      <ReportSheet />
      <DeleteChatDialog />
      <DeviceAlertHost />
      <ThreadModalsHost />
      <BackdropDialogsHost />
      <SharePickerHost />
      <LightboxHost />
      <GateNoteHost />
      <UndoToast />
    </>
  );
});

export const ChatDock = memo(function ChatDock() {
  useRememberOutsidePath();
  const shown = useSlice('ui.chat_shell', (s) => s?.shown ?? false);
  const mode = useDockMode();
  if (!shown) return null;

  return (
    <ProfileScope id="chat-dock">
      {mode !== 'hidden' && <DockPanel mode={mode} />}
      <ChatHosts />
    </ProfileScope>
  );
});
