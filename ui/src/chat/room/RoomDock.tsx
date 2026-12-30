import { memo, type ReactNode } from 'react';
import { useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { BackdropLayer } from '../backdrop/BackdropLayer';
import { UploadChip } from '../backdrop/UploadChip';
import { ChatThread } from '../thread/ChatThread';
import { MemberStrip } from './MemberStrip';
import { HandoffBanner, MutedBar, RoomExitCard, RoomQuiet } from './RoomBars';
import { RoomHeader } from './RoomHeader';
import { SuggestButton } from './SuggestButton';

const RoomDockInner = memo(function RoomDockInner({
  variant,
  onBack,
  extra,
}: {
  variant: 'page' | 'dock';
  onBack?: () => void;
  extra?: ReactNode;
}) {
  const shell = useSlice('ui.chat_room_shell', (s) => s);
  const roomCode = useSlice('ui.chat_room_header', (h) => h?.code);
  if (!shell?.active) return null;

  if (shell.exit) {
    return (
      <div data-ui="chat-room" className="ch-rm">
        <RoomExitCard exit={shell.exit} code={shell.exit_code} />
      </div>
    );
  }

  return (
    <div key={shell.conv_id ?? roomCode} data-ui="chat-room" className="ch-rm">
      <RoomHeader onBack={onBack} />
      <div data-ui="chat-room-stage" className="ch-rm-stage">
        <BackdropLayer convId={shell.conv_id} />
        <MemberStrip
          trailing={
            shell.can_suggest ? (
              <SuggestButton disabled={shell.muted !== null} direct={shell.is_moderator} />
            ) : null
          }
        />
        <div className="ch-rm-body">
          <HandoffBanner />
          {shell.is_host && <UploadChip convId={shell.conv_id} scope={null} />}
          <div className="ch-rm-body__slot">
            {shell.show_thread && shell.conv_id ? (
              <ChatThread
                key={shell.conv_id}
                conversationId={shell.conv_id}
                variant={variant}
                isRoom
                bare
                hideComposer={shell.muted !== null}
              />
            ) : (
              <RoomQuiet link={shell.link} purged={shell.purged} />
            )}
            {extra}
          </div>
        </div>
        {shell.show_thread && shell.muted && <MutedBar muted={shell.muted} />}
      </div>
    </div>
  );
});

export const RoomDock = memo(function RoomDock(props: {
  variant: 'page' | 'dock';
  onBack?: () => void;
  extra?: ReactNode;
}) {
  return (
    <ProfileScope id="chat-room-dock">
      <RoomDockInner {...props} />
    </ProfileScope>
  );
});
