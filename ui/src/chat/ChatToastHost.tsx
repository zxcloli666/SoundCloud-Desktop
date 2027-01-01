import { memo, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useMobileUi, useSlice } from '../core';
import type { ChatToast as ChatToastItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import {
  BellOffIcon,
  CloseIcon,
  MessageCircleIcon,
  MiniPlayerIcon,
  ReplyIcon,
  SendIcon,
} from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { chatErrorKey, convTitle } from './format';
import { useMoveToDock, useOpenChat } from './openChat';

const EMPTY_TOASTS: ReadonlyArray<ChatToastItem> = [];
const EDGE = 16;

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const QuickReply = memo(function QuickReply({ convId }: { convId: string }) {
  const t = useT();
  const textMax = useSlice('ui.chat_shell', (s) => s?.text_max ?? 4096);
  const busy = useSlice('ui.chat_toasts', (st) => st?.busy ?? false);
  const error = useSlice('ui.chat_toasts', (st) => st?.error ?? null);
  const [text, setText] = useState('');

  const send = () => {
    const body = text.trim();
    if (!body || busy) return;
    void rpc('ui.chat_quick_reply', { conv: convId, text: body }).catch(() => {});
  };

  const cancel = () => {
    void rpc('ui.chat_toast_reply_cancel', { conv: convId }).catch(() => {});
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
      <div className="ch-quick-reply">
        <input
          autoFocus
          value={text}
          maxLength={textMax}
          disabled={busy}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            e.stopPropagation();
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault();
              send();
            }
            if (e.key === 'Escape') cancel();
          }}
          placeholder={t('chNotifReplyPlaceholder')}
          className="ch-quick-reply__input"
        />
        <button
          type="button"
          disabled={!text.trim() || busy}
          onClick={send}
          aria-label={t('chNotifSend')}
          className="ch-quick-reply__send"
        >
          <SendIcon size={13} />
        </button>
      </div>
      {error && (
        <p style={{ margin: 0, fontSize: 11.5, color: 'rgb(var(--bad))' }}>
          {t(chatErrorKey(error))}
        </p>
      )}
    </div>
  );
});

const ChatToastCard = memo(function ChatToastCard({
  item,
  onOpen,
}: {
  item: ChatToastItem;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const mobile = useMobileUi();
  const moveToDock = useMoveToDock();
  const conv = useSlice(`chat_conv:${item.conv}`, (c) => c);
  const replying = useSlice('ui.chat_toasts', (st) => st?.replying_conv === item.conv);

  const hold = (held: boolean) => {
    void rpc('chat.toast_hold', { conv: item.conv, held }).catch(() => {});
  };
  const close = () => {
    if (replying) {
      void rpc('ui.chat_toast_reply_cancel', { conv: item.conv }).catch(() => {});
    }
    void rpc('chat.toast_dismiss', { conv: item.conv }).catch(() => {});
  };

  const anonymous = item.title === null && item.body.length === 0;
  const title = anonymous ? t('chNotifNewMessage') : item.title || convTitle(conv, t);
  const snippet = item.body.map((seg) => seg.text).join('');

  return (
    <div
      data-ui="chat-toast"
      role="status"
      onMouseEnter={() => hold(true)}
      onMouseLeave={() => !replying && hold(false)}
      className="ch-toast"
    >
      <div aria-hidden="true" className="ch-toast__bg" />
      <span aria-hidden="true" className="ch-toast__bar" />
      <div className="ch-toast__body">
        <div className="ch-toast__top">
          <button
            type="button"
            className="ch-toast__open"
            onClick={() => {
              onOpen(item.conv);
              close();
            }}
          >
            <span style={{ position: 'relative', flexShrink: 0 }}>
              {anonymous ? (
                <span className="ch-av-tile" style={{ width: 40, height: 40 }}>
                  <MessageCircleIcon size={17} />
                </span>
              ) : (
                <ConversationAvatar
                  id={item.conv}
                  kind={conv?.kind ?? 'direct'}
                  src={conv?.avatar ?? null}
                  name={title}
                  size={40}
                />
              )}
              {item.count > 1 && (
                <span
                  className="ch-pill"
                  style={{
                    position: 'absolute',
                    right: -6,
                    bottom: -4,
                    height: 16,
                    minWidth: 16,
                    fontSize: 10,
                  }}
                >
                  {t('chNotifMore', { n: item.count - 1 })}
                </span>
              )}
            </span>
            <span
              style={{ minWidth: 0, flex: 1, display: 'flex', flexDirection: 'column', gap: 2 }}
            >
              <span className="ch-row__title ch-row__title--fresh">
                {!anonymous && conv?.kind === 'direct' && conv.peer ? (
                  <StyledNick userId={conv.peer} name={title} compact />
                ) : (
                  title
                )}
              </span>
              {!anonymous && (
                <span
                  className="ch-row__trunc"
                  style={{ fontSize: 12.5, color: 'rgb(var(--ink) / 0.68)' }}
                >
                  {snippet || t('chNotifNewMessage')}
                </span>
              )}
            </span>
          </button>
          <button
            type="button"
            onClick={close}
            aria-label={t('chNotifClose')}
            className="ch-icon-round"
            style={{ width: 24, height: 24 }}
          >
            <CloseIcon size={12} />
          </button>
        </div>

        {replying ? (
          <QuickReply convId={item.conv} />
        ) : (
          <div className="ch-toast__acts">
            <button
              type="button"
              className="ch-toast__act"
              onClick={() =>
                void rpc('ui.chat_toast_reply_open', { conv: item.conv }).catch(() => {})
              }
            >
              <ReplyIcon size={12} />
              {t('chNotifReply')}
            </button>
            {!mobile && (
              <button
                type="button"
                className="ch-toast__act"
                onClick={() => {
                  moveToDock(item.conv);
                  close();
                }}
              >
                <MiniPlayerIcon size={12} />
                {t('chNotifOpenDock')}
              </button>
            )}
            <button
              type="button"
              className="ch-toast__act"
              onClick={() => {
                void rpc('ui.chat_mute_hours', { conv: item.conv, hours: 1 }).catch(() => {});
                close();
              }}
            >
              <BellOffIcon size={12} />
              {t('chNotifMute1h')}
            </button>
          </div>
        )}
      </div>
    </div>
  );
});

export const ChatToastHost = memo(function ChatToastHost() {
  const items = useSlice('chat.toasts', (list) => list ?? EMPTY_TOASTS);
  const openChat = useOpenChat();
  if (items.length === 0) return null;

  return createPortal(
    <div
      className="ch-toast-stack"
      style={{
        right: `calc(${EDGE}px + var(--right-float))`,
      }}
    >
      {items.map((item) => (
        <ChatToastCard key={item.conv} item={item} onOpen={openChat} />
      ))}
    </div>,
    portalRoot(),
  );
});
