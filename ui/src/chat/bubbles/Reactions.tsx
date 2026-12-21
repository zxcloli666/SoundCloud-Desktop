import { type FormEvent, type MouseEvent, memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ReactionGroup } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { EllipsisIcon, HeartIcon, ReplyIcon, SmilePlusIcon } from '../../ui';

const EMPTY_EMOJIS: readonly string[] = [];

export const Reactions = memo(function Reactions({
  convId,
  clientId,
  reactions,
}: {
  convId: string;
  clientId: string;
  reactions: readonly ReactionGroup[];
}) {
  if (reactions.length === 0) return null;

  const toggle = (emoji: string) => {
    void rpc('ui.chat_msg_react', { conv: convId, client_id: clientId, emoji }).catch(() => {});
  };

  return (
    <div data-ui="chat-reactions" className="ch-reacts">
      {reactions.map((r) => (
        <button
          key={r.emoji}
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            toggle(r.emoji);
          }}
          className={r.mine ? 'ch-react-pill is-mine' : 'ch-react-pill'}
        >
          <span className="ch-react-pill__em">{r.emoji}</span>
          <span className="ch-react-pill__n">{r.count}</span>
        </button>
      ))}
    </div>
  );
});

export const ReactionPicker = memo(function ReactionPicker({
  onPick,
  onClose,
}: {
  onPick: (emoji: string) => void;
  onClose: () => void;
}) {
  const t = useT();
  const quickEmojis = useSlice('ui.chat_thread_modals', (m) => m?.quick_emojis ?? EMPTY_EMOJIS);
  const [custom, setCustom] = useState('');

  const submitCustom = (e: FormEvent) => {
    e.preventDefault();
    const trimmed = custom.trim();
    if (!trimmed) return;
    onPick(trimmed);
    setCustom('');
    onClose();
  };

  return (
    <div
      data-ui="chat-reaction-picker"
      className="ch-react-picker"
      onClick={(e) => e.stopPropagation()}
    >
      <div className="ch-react-picker__row">
        {quickEmojis.map((em) => (
          <button
            key={em}
            type="button"
            onClick={() => {
              onPick(em);
              onClose();
            }}
            className="ch-react-picker__btn"
          >
            {em}
          </button>
        ))}
      </div>
      <form onSubmit={submitCustom} className="ch-react-picker__custom">
        <input
          type="text"
          value={custom}
          onChange={(e) => setCustom(e.target.value)}
          placeholder={t('chThActOtherEmoji')}
          maxLength={12}
          className="ch-react-picker__input"
        />
      </form>
    </div>
  );
});

export const HoverActions = memo(function HoverActions({
  convId,
  clientId,
  canReact,
  canReply,
  mine,
  pickerOpen,
  onTogglePicker,
  onOpenMenu,
}: {
  convId: string;
  clientId: string;
  canReact: boolean;
  canReply: boolean;
  mine: boolean;
  pickerOpen: boolean;
  onTogglePicker: () => void;
  onOpenMenu: (e: MouseEvent<HTMLButtonElement>) => void;
}) {
  const t = useT();

  const pickEmoji = (emoji: string) => {
    void rpc('ui.chat_msg_react', { conv: convId, client_id: clientId, emoji }).catch(() => {});
  };

  const reply = () => {
    void rpc('chat.compose_reply', { conv: convId, client_id: clientId }).catch(() => {});
  };

  return (
    <div
      className={
        pickerOpen
          ? mine
            ? 'ch-hover-acts is-mine is-open'
            : 'ch-hover-acts is-open'
          : mine
            ? 'ch-hover-acts is-mine'
            : 'ch-hover-acts'
      }
    >
      {canReact && (
        <>
          <button
            type="button"
            title={t('chThActQuickReact')}
            aria-label={t('chThActQuickReact')}
            onClick={() => pickEmoji('❤️')}
            className="ch-hover-acts__btn"
          >
            <HeartIcon size={13} />
          </button>
          <button
            type="button"
            title={t('chThActReact')}
            aria-label={t('chThActReact')}
            onClick={onTogglePicker}
            className="ch-hover-acts__btn"
          >
            <SmilePlusIcon size={13} />
          </button>
        </>
      )}
      {canReply && (
        <button
          type="button"
          title={t('chThActReply')}
          aria-label={t('chThActReply')}
          onClick={reply}
          className="ch-hover-acts__btn"
        >
          <ReplyIcon size={13} />
        </button>
      )}
      <button
        type="button"
        title={t('chThActMore')}
        aria-label={t('chThActMore')}
        onClick={onOpenMenu}
        className="ch-hover-acts__btn"
      >
        <EllipsisIcon size={13} />
      </button>
      {pickerOpen && <ReactionPicker onPick={pickEmoji} onClose={onTogglePicker} />}
    </div>
  );
});
