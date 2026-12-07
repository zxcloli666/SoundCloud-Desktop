import { memo } from 'react';
import { useSlice } from '../../core';
import type { ChatReply, ChatTick } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import {
  CheckCheckIcon,
  CheckIcon,
  ClockIcon,
  ImagePlusIcon,
  PinIcon,
  TimerIcon,
  TriangleAlertIcon,
} from '../../ui';
import { formatExpiryLeft, formatMsgClock, senderColor } from '../threadFormat';

export const ReplyQuote = memo(function ReplyQuote({
  reply,
  onJump,
}: {
  reply: ChatReply;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const user = useSlice(reply.author ? `chat_user:${reply.author}` : 'chat_user:', (u) =>
    reply.author ? u : undefined,
  );
  const authorName = user?.name || t('chThReplyMissing');
  const snippet =
    reply.kind === 'deleted'
      ? t('chThBubDeleted')
      : reply.kind === 'locked'
        ? t('chThBubLocked')
        : reply.snippet.trim() || t('chThReplyGone');

  return (
    <button
      type="button"
      onClick={(e) => {
        e.stopPropagation();
        onJump(reply.seq);
      }}
      className="ch-reply-quote"
      style={reply.author ? { borderLeftColor: senderColor(reply.author) } : undefined}
    >
      <span className="ch-reply-quote__author">{authorName}</span>
      <span className="ch-reply-quote__snippet">{snippet}</span>
    </button>
  );
});

const ExpiryBadge = memo(function ExpiryBadge({ expiresAt }: { expiresAt: number }) {
  const t = useT();
  const nowMs = useSlice('ui.chat_thread_clock', (c) => c?.expiryNowMs ?? 0);
  const label = formatExpiryLeft(expiresAt, nowMs, t);
  if (!label) return null;
  return (
    <span title={t('chThBubExpiresIn', { time: label })} className="ch-bub__exp">
      <TimerIcon size={10} />
      <span>{label}</span>
    </span>
  );
});

export const Ticks = memo(function Ticks({ tick }: { tick: ChatTick }) {
  const t = useT();
  switch (tick) {
    case 'sending':
      return (
        <span title={t('chThTickPending')} className="ch-tick is-sending">
          <ClockIcon size={11} />
        </span>
      );
    case 'sent':
      return (
        <span title={t('chThTickSent')} className="ch-tick is-sent">
          <CheckIcon size={12} />
        </span>
      );
    case 'delivered':
      return (
        <span title={t('chThTickDelivered')} className="ch-tick is-delivered">
          <CheckCheckIcon size={12} />
        </span>
      );
    case 'read':
      return (
        <span title={t('chThTickRead')} className="ch-tick is-read">
          <CheckCheckIcon size={12} />
        </span>
      );
    case 'failed':
      return (
        <span title={t('chThTickFailed')} className="ch-tick is-failed">
          <TriangleAlertIcon size={12} />
        </span>
      );
  }
});

export const BubbleMeta = memo(function BubbleMeta({
  at,
  editedAt,
  expiresAt,
  pinned,
  tick,
}: {
  at: number;
  editedAt: number | null;
  expiresAt: number | null;
  pinned: boolean;
  tick: ChatTick | null;
}) {
  const t = useT();
  const lang = useLang();
  return (
    <span className="ch-bub__meta">
      {pinned && (
        <span className="ch-bub__pin">
          <PinIcon size={10} />
        </span>
      )}
      {expiresAt !== null && <ExpiryBadge expiresAt={expiresAt} />}
      {editedAt !== null && <span className="ch-bub__edited">{t('chThBubEdited')}</span>}
      <time className="ch-bub__time">{formatMsgClock(at, lang)}</time>
      {tick && <Ticks tick={tick} />}
    </span>
  );
});

export interface MediaBubbleSlotProps {
  convId: string;
  mediaIds: readonly string[];
}

export const MediaBubbleSlot = memo(function MediaBubbleSlot({
  convId,
  mediaIds,
}: MediaBubbleSlotProps) {
  const t = useT();
  if (mediaIds.length === 0) return null;
  const shown = mediaIds.slice(0, 4);
  const extra = mediaIds.length - shown.length;
  return (
    <div
      data-ui="chat-media-slot"
      data-conv={convId}
      data-count={mediaIds.length}
      className={shown.length > 1 ? 'ch-media-slot is-grid' : 'ch-media-slot'}
    >
      {shown.map((id, i) => (
        <div key={id} className="ch-media-slot__tile">
          <ImagePlusIcon size={20} />
          <span className="ch-media-slot__label">
            {i === shown.length - 1 && extra > 0 ? `+${extra}` : t('chPrevImage')}
          </span>
        </div>
      ))}
    </div>
  );
});
