import { memo } from 'react';
import { useSlice } from '../../core';
import type { ChatReply, ChatTick } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import {
  CheckCheckIcon,
  CheckIcon,
  ClockIcon,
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
  const lookupAuthor = reply.webhook_name ? null : reply.author;
  const user = useSlice(lookupAuthor ? `chat_user:${lookupAuthor}` : 'chat_user:', (u) =>
    lookupAuthor ? u : undefined,
  );
  const historyLocked = useSlice('ui.chat_devices', (d) =>
    reply.kind === 'locked' ? Boolean(d?.history_locked) : false,
  );
  const authorName = reply.webhook_name || user?.name || t('chThReplyMissing');
  const colorSeed = reply.webhook_name || reply.author;
  const snippet =
    reply.kind === 'deleted'
      ? t('chThBubDeleted')
      : reply.kind === 'locked'
        ? historyLocked
          ? t('chThBubLocked')
          : t('chThBubKeyUnavailable')
        : reply.snippet.trim() || (reply.has_media ? t('chPrevImage') : t('chThReplyGone'));

  return (
    <button
      type="button"
      onClick={(e) => {
        e.stopPropagation();
        onJump(reply.seq);
      }}
      className="ch-reply-quote"
      style={colorSeed ? { borderLeftColor: senderColor(colorSeed) } : undefined}
    >
      <span className="ch-reply-quote__author">
        {lookupAuthor ? <StyledNick userId={lookupAuthor} name={authorName} compact /> : authorName}
      </span>
      <span className="ch-reply-quote__snippet">{snippet}</span>
    </button>
  );
});

const ExpiryBadge = memo(function ExpiryBadge({ expiresAt }: { expiresAt: number }) {
  const t = useT();
  const nowMs = useSlice('ui.chat_thread_clock', (c) => c?.expiry_now_ms ?? 0);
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
