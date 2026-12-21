import { memo, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../../core';
import type { ChatMsg, MessageActions } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  CopyIcon,
  FlagIcon,
  MenuSeparator,
  PencilIcon,
  PinIcon,
  RefreshIcon,
  ReplyIcon,
  TrashIcon,
  UserIcon,
} from '../../ui';
import { openUserProfile } from '../format';
import { ForwardIcon } from '../threadIcons';
import { PublicUserMenuItems } from './PublicUserMenuItems';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const MessageContextMenu = memo(function MessageContextMenu({
  convId,
  msg,
  isPublic,
  x,
  y,
  onClose,
}: {
  convId: string;
  msg: ChatMsg;
  isPublic: boolean;
  x: number;
  y: number;
  onClose: () => void;
}) {
  const t = useT();
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [actions, setActions] = useState<MessageActions | null>(null);
  const authorId = msg.webhook ? null : msg.author;
  const author = useSlice(authorId ? `chat_user:${authorId}` : 'chat_user:', (u) =>
    authorId ? u : undefined,
  );

  useEffect(() => {
    let alive = true;
    void rpc('chat.actions', { conv: convId, client_id: msg.client_id })
      .then((res) => {
        if (alive) setActions(res);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [convId, msg.client_id]);

  const ready = actions !== null;
  useLayoutEffect(() => {
    const el = menuRef.current;
    if (!el) return;
    el.dataset.ready = ready ? '1' : '0';
    const rect = el.getBoundingClientRect();
    const left = Math.max(8, Math.min(x, window.innerWidth - (rect.width || 220) - 8));
    const top = Math.max(8, Math.min(y, window.innerHeight - (rect.height || 260) - 8));
    el.style.left = `${left}px`;
    el.style.top = `${top}px`;
    el.style.visibility = 'visible';
  }, [x, y, ready]);

  useEffect(() => {
    const onDown = (e: PointerEvent) => {
      if (e.target instanceof Node && menuRef.current?.contains(e.target)) return;
      onClose();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('pointerdown', onDown, true);
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('resize', onClose);
    return () => {
      window.removeEventListener('pointerdown', onDown, true);
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('resize', onClose);
    };
  }, [onClose]);

  const plainText = msg.parts
    .map((p) => p.text)
    .join('')
    .trim();
  const authorName = msg.webhook ? msg.webhook.name : author?.name || msg.author;
  const run = (fn: () => void) => {
    onClose();
    fn();
  };

  return createPortal(
    <div
      ref={menuRef}
      role="menu"
      data-ui="chat-msg-menu"
      className="ui-menu ch-msg-menu"
      style={{ left: '-9999px', top: '-9999px', visibility: 'hidden' }}
      onContextMenu={(e) => e.preventDefault()}
    >
      {actions?.retry && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            run(() => void rpc('ui.chat_msg_retry', { conv: convId, client_id: msg.client_id }))
          }
        >
          <span className="ui-menu__icon">
            <RefreshIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActRetry')}</span>
        </button>
      )}
      {actions?.reply && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            run(() => void rpc('chat.compose_reply', { conv: convId, client_id: msg.client_id }))
          }
        >
          <span className="ui-menu__icon">
            <ReplyIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActReply')}</span>
        </button>
      )}
      {actions?.forward && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            run(
              () =>
                void rpc('ui.chat_msg_forward_open', { conv: convId, client_id: msg.client_id }),
            )
          }
        >
          <span className="ui-menu__icon">
            <ForwardIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActForward')}</span>
        </button>
      )}
      {plainText && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() => run(() => void navigator.clipboard.writeText(plainText).catch(() => {}))}
        >
          <span className="ui-menu__icon">
            <CopyIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActCopy')}</span>
        </button>
      )}
      {actions?.edit && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            run(() => void rpc('chat.compose_edit', { conv: convId, client_id: msg.client_id }))
          }
        >
          <span className="ui-menu__icon">
            <PencilIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActEdit')}</span>
        </button>
      )}
      {actions?.pin && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() =>
            run(
              () =>
                void rpc('ui.chat_msg_pin', {
                  conv: convId,
                  client_id: msg.client_id,
                  pinned: !msg.pinned,
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            <PinIcon size={14} />
          </span>
          <span className="ui-menu__label">{msg.pinned ? t('chThActUnpin') : t('chThActPin')}</span>
        </button>
      )}
      {!msg.mine && !msg.webhook && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item"
          onClick={() => run(() => openUserProfile(msg.author))}
        >
          <span className="ui-menu__icon">
            <UserIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActProfile')}</span>
        </button>
      )}
      {actions?.can_sanction && isPublic && !msg.webhook && (
        <PublicUserMenuItems
          convId={convId}
          userId={msg.author}
          authorName={authorName}
          avatar={author?.avatar ?? null}
          onRun={run}
        />
      )}
      {((actions?.report && !msg.webhook) ||
        actions?.delete ||
        actions?.delete_for_all ||
        actions?.discard) && <MenuSeparator />}
      {actions?.report && !msg.webhook && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item is-danger"
          onClick={() =>
            run(
              () =>
                void rpc('ui.chat_open_report', {
                  conv: convId,
                  user_id: msg.author,
                  name: authorName,
                  seq_from: msg.seq ?? 0,
                  seq_to: msg.seq ?? 0,
                }),
            )
          }
        >
          <span className="ui-menu__icon">
            <FlagIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActReport')}</span>
        </button>
      )}
      {actions?.discard && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item is-danger"
          onClick={() =>
            run(() => void rpc('ui.chat_msg_discard', { conv: convId, client_id: msg.client_id }))
          }
        >
          <span className="ui-menu__icon">
            <TrashIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActDiscard')}</span>
        </button>
      )}
      {(actions?.delete || actions?.delete_for_all) && !actions?.discard && (
        <button
          type="button"
          role="menuitem"
          className="ui-menu__item is-danger"
          onClick={() =>
            run(
              () => void rpc('ui.chat_msg_delete_open', { conv: convId, client_id: msg.client_id }),
            )
          }
        >
          <span className="ui-menu__icon">
            <TrashIcon size={14} />
          </span>
          <span className="ui-menu__label">{t('chThActDelete')}</span>
        </button>
      )}
    </div>,
    portalRoot(),
  );
});
