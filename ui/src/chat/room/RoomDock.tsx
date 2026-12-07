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
  if (!shell?.active) return null;

  if (shell.exit) {
    return (
      <div data-ui="chat-room" className="ch-rm">
        <RoomExitCard exit={shell.exit} code={shell.exitCode} />
      </div>
    );
  }

  return (
    <div data-ui="chat-room" className="ch-rm">
      <RoomHeader onBack={onBack} />
      <div data-ui="chat-room-stage" className="ch-rm-stage">
        <BackdropLayer convId={shell.convId} />
        <MemberStrip
          trailing={
            shell.canSuggest ? (
              <SuggestButton disabled={shell.muted !== null} direct={shell.isModerator} />
            ) : null
          }
        />
        <div className="ch-rm-body">
          <HandoffBanner />
          {shell.isHost && <UploadChip convId={shell.convId} scope={null} />}
          <div className="ch-rm-body__slot">
            {shell.showThread && shell.convId ? (
              <ChatThread
                key={shell.convId}
                conversationId={shell.convId}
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
        {shell.showThread && shell.muted && <MutedBar muted={shell.muted} />}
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
