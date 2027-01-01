import { memo } from 'react';
import { BackdropDialogsHost } from './backdrop/BackdropDialogsHost';
import { ChatToastHost } from './ChatToastHost';
import { DeleteChatDialog } from './DeleteChatDialog';
import { DeviceAlertHost } from './DeviceAlertHost';
import { LightboxHost } from './media/Lightbox';
import { GateNoteHost } from './media/StarPreview';
import { NewChatSheet } from './NewChatSheet';
import { useDockHotkey, useNotifyOpen } from './openChat';
import { ReportSheet } from './ReportSheet';
import { SharePickerHost } from './share/SharePickerHost';
import { UndoToast } from './storage/UndoToast';
import { ThreadModalsHost } from './thread/ThreadModalsHost';

export const ChatHosts = memo(function ChatHosts() {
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
