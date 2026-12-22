import { type KeyboardEvent, type MouseEvent, memo } from 'react';
import { useSlice } from '../core';
import type { ChatConv, ChatConvLast } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import {
  BellOffIcon,
  EllipsisIcon,
  ImageIcon,
  LockIcon,
  MusicNoteIcon,
  PinIcon,
  TimerIcon,
} from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { convTitle, formatRowTimeAt, unreadLabel } from './format';
import { TypingDots } from './TypingDots';

export const ROW_HEIGHT = 64;

export type RowMenuTrigger = (
  event: Pick<MouseEvent, 'clientX' | 'clientY' | 'preventDefault'>,
  conv: ChatConv,
) => void;

const LockedPreview = memo(function LockedPreview() {
  const t = useT();
  const historyLocked = useSlice('ui.chat_devices', (d) => Boolean(d?.history_locked));
  return (
    <>
      <LockIcon size={11} />
      <span className="ch-row__trunc">
        {historyLocked ? t('chPrevLocked') : t('chPrevKeyUnavailable')}
      </span>
    </>
  );
});

const PreviewBody = memo(function PreviewBody({ last }: { last: ChatConvLast }) {
  const t = useT();
  const you = last.mine ? <span className="ch-row__you">{t('chYou')}:</span> : null;
  switch (last.kind) {
    case 'text':
      return (
        <>
          {you}
          <span className="ch-row__trunc">{last.snippet}</span>
        </>
      );
    case 'embed':
      return (
        <>
          {you}
          <MusicNoteIcon size={12} />
          <span className="ch-row__trunc">{last.snippet || t('chPrevEmbed')}</span>
        </>
      );
    case 'image':
      return (
        <>
          {you}
          <ImageIcon size={12} />
          <span className="ch-row__trunc">{t('chPrevImage')}</span>
        </>
      );
    case 'system':
      return (
        <span className="ch-row__trunc" style={{ fontStyle: 'italic' }}>
          {last.snippet}
        </span>
      );
    case 'deleted':
      return (
        <span className="ch-row__trunc" style={{ fontStyle: 'italic', opacity: 0.7 }}>
          {t('chPrevDeleted')}
        </span>
      );
    case 'locked':
      return <LockedPreview />;
    default:
      return <span className="ch-row__trunc">{t('chPrevUnknown')}</span>;
  }
});

const RowTypingOrPreview = memo(function RowTypingOrPreview({
  id,
  draft,
  last,
}: {
  id: string;
  draft: boolean;
  last: ChatConvLast | null;
}) {
  const t = useT();
  const typingCount = useSlice(`chat_typing:${id}`, (tp) => (tp ? tp.names.length + tp.more : 0));

  if (typingCount > 0) {
    return (
      <span className="ch-row__typing">
        <TypingDots />
        <span className="ch-row__trunc">
          {typingCount > 1 ? t('chTypingMany', { count: typingCount }) : t('chTyping')}
        </span>
      </span>
    );
  }
  return (
    <span className="ch-row__prev">
      {draft && <span className="ch-row__draft">{t('chDraft')}</span>}
      {last && <PreviewBody last={last} />}
    </span>
  );
});

export const ConversationRow = memo(function ConversationRow({
  id,
  selected,
  onOpen,
  onMenu,
}: {
  id: string;
  selected: boolean;
  onOpen: (convId: string) => void;
  onMenu: RowMenuTrigger;
}) {
  const t = useT();
  const lang = useLang();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const conv = useSlice(`chat_conv:${id}`, (c) => c);
  const timeKind = useSlice(`ui_chat_time:${id}`, (tm) => tm?.kind);
  if (!conv) return null;

  const title = convTitle(conv, t);
  const fresh = conv.unread > 0 && !conv.muted;
  const glow = perf === 'beauty';

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onOpen(conv.id);
    }
  };

  return (
    <ProfileScope id={`chat-row:${conv.id}`}>
      <div
        role="button"
        tabIndex={0}
        data-ui="chat-row"
        data-kind={conv.kind}
        aria-current={selected ? 'true' : undefined}
        onClick={() => onOpen(conv.id)}
        onKeyDown={onKeyDown}
        onContextMenu={(event) => onMenu(event, conv)}
        className="ch-row"
      >
        {fresh && !selected && <span aria-hidden="true" className="ch-row__bar" />}
        <ConversationAvatar
          id={conv.id}
          kind={conv.kind}
          src={conv.avatar}
          name={title}
          size={44}
        />
        <div className="ch-row__body">
          <div className="ch-row__top">
            <span className={fresh ? 'ch-row__title ch-row__title--fresh' : 'ch-row__title'}>
              {conv.kind === 'direct' && conv.peer ? (
                <StyledNick userId={conv.peer} name={title} compact />
              ) : (
                title
              )}
            </span>
            {conv.locked && (
              <span className="ch-row__meta-ico">
                <LockIcon size={11} />
              </span>
            )}
            {conv.ttl !== null && <TimerIcon size={11} className="ch-row__meta-ico" />}
            {conv.muted && <BellOffIcon size={11} className="ch-row__meta-ico" />}
            <span
              className={
                fresh
                  ? 'ch-row__time ch-row__time--fresh ch-row__time--hover-hide'
                  : 'ch-row__time ch-row__time--hover-hide'
              }
            >
              {formatRowTimeAt(conv.last?.at, timeKind, lang)}
            </span>
          </div>
          <div className="ch-row__bot">
            <RowTypingOrPreview id={conv.id} draft={conv.draft} last={conv.last} />
            <span style={{ marginLeft: 'auto', flexShrink: 0 }}>
              {conv.mention ? (
                <span className={glow ? 'ch-pill ch-pill--glow' : 'ch-pill'}>@</span>
              ) : conv.unread > 0 ? (
                <span
                  className={
                    conv.muted ? 'ch-pill ch-pill--dim' : glow ? 'ch-pill ch-pill--glow' : 'ch-pill'
                  }
                >
                  {unreadLabel(conv.unread)}
                </span>
              ) : conv.pinned ? (
                <span className="ch-row__meta-ico">
                  <PinIcon size={12} />
                </span>
              ) : null}
            </span>
          </div>
        </div>
        <button
          type="button"
          tabIndex={-1}
          aria-label={t('chMenuMore')}
          onClick={(event) => {
            event.stopPropagation();
            onMenu(event, conv);
          }}
          className="ch-row__more"
        >
          <EllipsisIcon size={14} />
        </button>
      </div>
    </ProfileScope>
  );
});
