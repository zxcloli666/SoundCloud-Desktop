import { memo } from 'react';
import { useSlice } from '../../core';
import type { ChatMsg, MemberRole } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { StaffMark } from '../ConversationAvatar';
import { EmbedCard } from '../embeds/EmbedCard';
import { openUserProfile } from '../format';
import { MediaBubble, useHasBubbleMedia } from '../media/MediaBubble';
import { senderColor } from '../threadFormat';
import { ForwardIcon } from '../threadIcons';
import { BubbleMeta, ReplyQuote } from './BubbleParts';
import { MessageText } from './MessageText';
import { Reactions } from './Reactions';

const LockedBubbleLabel = memo(function LockedBubbleLabel() {
  const t = useT();
  const historyLocked = useSlice('ui.chat_devices', (d) => Boolean(d?.history_locked));
  return <>{historyLocked ? t('chThBubLocked') : t('chThBubKeyUnavailable')}</>;
});

export const Bubble = memo(function Bubble({
  convId,
  msg,
  showSender,
  senderName,
  senderRole,
  onJump,
}: {
  convId: string;
  msg: ChatMsg;
  showSender: boolean;
  senderName: string;
  senderRole: MemberRole | null;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const isTombstone = msg.kind === 'deleted' || msg.kind === 'locked' || msg.kind === 'unknown';
  const hasText = msg.parts.length > 0;
  const hasEmbeds = msg.embeds.length > 0;
  const hasMedia = useHasBubbleMedia(msg);
  const mediaOnly =
    !isTombstone && !hasText && !hasEmbeds && msg.reactions.length === 0 && hasMedia;

  const groupCls =
    msg.first && msg.last ? 'is-single' : msg.first ? 'is-first' : msg.last ? 'is-last' : 'is-mid';

  const cls = [
    'ch-bub',
    msg.mine ? 'is-mine' : 'is-peer',
    groupCls,
    isTombstone && 'is-tombstone',
    mediaOnly && 'is-media-only',
    msg.mentions_me && 'is-ping',
  ]
    .filter(Boolean)
    .join(' ');

  if (isTombstone) {
    return (
      <div data-ui="chat-bubble" data-kind={msg.kind} className={cls}>
        <span className="ch-bub__tomb">
          {msg.kind === 'deleted' ? (
            t('chThBubDeleted')
          ) : msg.kind === 'locked' ? (
            <LockedBubbleLabel />
          ) : (
            t('chThBubUnknown')
          )}
        </span>
        <BubbleMeta at={msg.at} editedAt={null} expiresAt={null} pinned={false} tick={msg.tick} />
      </div>
    );
  }

  return (
    <div data-ui="chat-bubble" data-kind="text" className={cls}>
      {showSender && (
        <div className="ch-bub__sender">
          {msg.webhook ? (
            <>
              <span
                className="ch-bub__sender-name"
                style={{ color: senderColor(msg.webhook.name) }}
              >
                {senderName}
              </span>
              <span className="ch-bub__webhook-badge">
                {msg.webhook.source === 'discord' ? 'Discord' : t('chThWebhookBadge')}
              </span>
            </>
          ) : (
            <>
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  openUserProfile(msg.author);
                }}
                className="ch-bub__sender-btn"
                style={{ color: senderColor(msg.author) }}
              >
                <StyledNick userId={msg.author} name={senderName} compact />
              </button>
              {senderRole && <StaffMark role={senderRole} size={11} />}
              <UserTagBadge userId={msg.author} compact />
            </>
          )}
        </div>
      )}
      {msg.forward && (
        <div className="ch-bub__fwd">
          <ForwardIcon size={11} />
          <span>{t('chThBubForwarded', { name: msg.forward.name })}</span>
        </div>
      )}
      {msg.reply && <ReplyQuote reply={msg.reply} onJump={onJump} />}
      {hasMedia && <MediaBubble convId={convId} msg={msg} solo={mediaOnly} />}
      {hasText && <MessageText parts={msg.parts} />}
      {hasEmbeds && (
        <div className="ch-bub__embeds">
          {msg.embeds.map((embed) => (
            <EmbedCard key={embed.urn} embed={embed} />
          ))}
        </div>
      )}
      {msg.reactions.length > 0 && (
        <Reactions convId={convId} clientId={msg.client_id} reactions={msg.reactions} />
      )}
      {!mediaOnly && (
        <BubbleMeta
          at={msg.at}
          editedAt={msg.edited_at}
          expiresAt={msg.expires_at}
          pinned={msg.pinned}
          tick={msg.tick}
        />
      )}
    </div>
  );
});
