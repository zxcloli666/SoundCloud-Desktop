import { type MouseEvent, memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { Avatar, RefreshIcon } from '../../ui';
import { openUserProfile } from '../format';
import { SystemRow } from '../thread/Separators';
import { Bubble } from './Bubble';
import { MessageContextMenu } from './MessageContextMenu';
import { HoverActions } from './Reactions';

interface MenuPos {
  x: number;
  y: number;
}

const MessageRowInner = memo(function MessageRowInner({
  convId,
  clientId,
  groupLike,
  isPublic,
  highlighted,
  onJump,
}: {
  convId: string;
  clientId: string;
  groupLike: boolean;
  isPublic: boolean;
  highlighted: boolean;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const msg = useSlice(`chat_msg:${convId}:${clientId}`, (m) => m);
  const webhook = msg?.webhook ?? null;
  const authorId = msg && !msg.mine && !webhook ? msg.author : null;
  const author = useSlice(authorId ? `chat_user:${authorId}` : 'chat_user:', (u) =>
    authorId ? u : undefined,
  );
  const senderRole = useSlice(
    isPublic && authorId ? `chat_members:${convId}` : 'chat_members:',
    (m) => {
      if (!isPublic || !authorId || !m) return null;
      const found = m.list.find((item) => item.user_id === authorId);
      return found && found.role !== 'member' ? found.role : null;
    },
  );

  const [revealed, setRevealed] = useState(false);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [menuPos, setMenuPos] = useState<MenuPos | null>(null);

  const openMenuAt = useCallback((x: number, y: number) => {
    setPickerOpen(false);
    setMenuPos({ x, y });
  }, []);

  const onContextMenu = useCallback(
    (e: MouseEvent<HTMLDivElement>) => {
      e.preventDefault();
      openMenuAt(e.clientX, e.clientY);
    },
    [openMenuAt],
  );

  const onMoreClick = useCallback(
    (e: MouseEvent<HTMLButtonElement>) => {
      const rect = e.currentTarget.getBoundingClientRect();
      openMenuAt(rect.left, rect.bottom + 4);
    },
    [openMenuAt],
  );

  if (!msg) return null;
  if (msg.kind === 'system' && msg.system) {
    return <SystemRow row={msg.system} />;
  }

  const isBlocked = Boolean(!msg.mine && !webhook && author?.blocked && !revealed);
  const senderName = webhook ? webhook.name : author?.name || msg.author;
  const avatarSrc = webhook ? webhook.avatar : (author?.avatar ?? null);
  const showAvatarCol = groupLike && !msg.mine;
  const showAvatar = showAvatarCol && msg.last;
  const showSender = groupLike && !msg.mine && msg.first;
  const isTombstone = msg.kind === 'deleted' || msg.kind === 'locked' || msg.kind === 'unknown';
  const canInteract = !isTombstone && msg.seq !== null;

  const rowCls = [
    'ch-mrow',
    msg.mine ? 'is-mine' : 'is-peer',
    msg.first && 'is-first',
    msg.last && 'is-last',
    highlighted && 'is-highlighted',
  ]
    .filter(Boolean)
    .join(' ');

  if (isBlocked) {
    return (
      <div data-ui="chat-msg-row" data-client-id={clientId} className={rowCls}>
        <button type="button" onClick={() => setRevealed(true)} className="ch-bub ch-bub--blocked">
          {t('chThBubBlocked')}
        </button>
      </div>
    );
  }

  return (
    <div
      data-ui="chat-msg-row"
      data-client-id={clientId}
      data-seq={msg.seq ?? undefined}
      onContextMenu={onContextMenu}
      className={rowCls}
    >
      {showAvatarCol && (
        <div className="ch-mrow__av">
          {showAvatar &&
            (webhook ? (
              <div className="ch-mrow__av-static">
                <Avatar src={avatarSrc} alt={senderName} size={28} />
              </div>
            ) : (
              <button
                type="button"
                onClick={() => openUserProfile(msg.author)}
                className="ch-mrow__av-btn"
              >
                <Avatar src={avatarSrc} alt={senderName} size={28} />
              </button>
            ))}
        </div>
      )}
      <div className="ch-mrow__body">
        {msg.mine && msg.tick === 'failed' && (
          <button
            type="button"
            title={t('chThActRetry')}
            aria-label={t('chThActRetry')}
            onClick={() =>
              void rpc('ui.chat_msg_retry', { conv: convId, client_id: msg.client_id }).catch(
                () => {},
              )
            }
            className="ch-mrow__retry"
          >
            <RefreshIcon size={13} />
          </button>
        )}
        <Bubble
          convId={convId}
          msg={msg}
          showSender={showSender}
          senderName={senderName}
          senderRole={senderRole}
          onJump={onJump}
        />
        <HoverActions
          convId={convId}
          clientId={msg.client_id}
          canReact={canInteract}
          canReply={canInteract}
          mine={msg.mine}
          pickerOpen={pickerOpen}
          onTogglePicker={() => setPickerOpen((v) => !v)}
          onOpenMenu={onMoreClick}
        />
      </div>
      {menuPos && (
        <MessageContextMenu
          convId={convId}
          msg={msg}
          isPublic={isPublic}
          x={menuPos.x}
          y={menuPos.y}
          onClose={() => setMenuPos(null)}
        />
      )}
    </div>
  );
});

export const MessageRow = memo(function MessageRow(props: {
  convId: string;
  clientId: string;
  groupLike: boolean;
  isPublic: boolean;
  highlighted: boolean;
  onJump: (seq: number) => void;
}) {
  return (
    <ProfileScope id={`chat-msg:${props.clientId}`}>
      <MessageRowInner {...props} />
    </ProfileScope>
  );
});
