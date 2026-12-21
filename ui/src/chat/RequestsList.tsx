import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatConv, ChatRequestAction } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate, useRoute } from '../router';
import { BanIcon, CheckIcon, CloseIcon, FlagIcon } from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { convTitle } from './format';
import { ListEmpty, ListSkeleton } from './ListEmpty';

const EMPTY_IDS: ReadonlyArray<string> = [];

function sameIds(a: ReadonlyArray<string>, b: ReadonlyArray<string>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export const RequestActions = memo(function RequestActions({
  conv,
  wide,
}: {
  conv: ChatConv;
  wide: boolean;
}) {
  const t = useT();
  const route = useRoute();
  const busy = useSlice('ui.chat_list', (l) => l?.busy_requests.includes(conv.id) ?? false);

  const act = (action: ChatRequestAction) => {
    if (busy) return;
    const convId = conv.id;
    void rpc('ui.chat_request_act', { conv: convId, action })
      .then((closed) => {
        if (closed && route.kind === 'chats' && route.id === convId) {
          navigate('/chats');
        }
      })
      .catch(() => {});
  };

  const stop = (action: ChatRequestAction) => (e: { stopPropagation: () => void }) => {
    e.stopPropagation();
    act(action);
  };

  return (
    <div className="ch-req-acts">
      {wide && conv.kind === 'direct' && conv.peer && (
        <button
          type="button"
          disabled={busy}
          title={t('chReqReport')}
          aria-label={t('chReqReport')}
          onClick={stop('report')}
          className="ch-btn-round"
        >
          <FlagIcon size={14} />
        </button>
      )}
      {wide && conv.peer && (
        <button
          type="button"
          disabled={busy}
          title={t('chReqBlock')}
          aria-label={t('chReqBlock')}
          onClick={stop('block')}
          className="ch-btn-round ch-btn-round--danger"
        >
          <BanIcon size={14} />
        </button>
      )}
      <button
        type="button"
        disabled={busy}
        title={t('chReqDecline')}
        aria-label={t('chReqDecline')}
        onClick={stop('decline')}
        className="ch-btn-round ch-btn-round--outline"
      >
        <CloseIcon size={14} />
      </button>
      <button type="button" disabled={busy} onClick={stop('accept')} className="ch-btn-accept">
        <CheckIcon size={13} />
        {t('chReqAccept')}
      </button>
    </div>
  );
});

export const RequestBar = memo(function RequestBar({ conv }: { conv: ChatConv }) {
  const t = useT();
  const title = convTitle(conv, t);
  const label =
    conv.kind === 'group'
      ? t('chReqInvitedBy', { name: title })
      : t('chReqWantsToWrite', { name: title });

  return (
    <div data-ui="chat-requests" className="ch-req-bar">
      <div className="ch-req-bar__copy">
        <span className="ch-req-bar__tag">{t('chReqBadge')}</span>
        <span>{label}</span>
      </div>
      <RequestActions conv={conv} wide />
    </div>
  );
});

const RequestRow = memo(function RequestRow({
  id,
  selected,
  onOpen,
}: {
  id: string;
  selected: boolean;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const conv = useSlice(`chat_conv:${id}`, (c) => c);
  if (!conv) return null;

  const title = convTitle(conv, t);
  const group = conv.kind === 'group';
  const count = Math.max(1, conv.unread);
  const sub = group
    ? t('chReqGroupInvite', { name: title })
    : t(count === 1 ? 'chReqMessagesOne' : 'chReqMessagesMany', { count });
  const preview = conv.last?.kind === 'text' ? conv.last.snippet : '';

  return (
    <ProfileScope id={`chat-req:${conv.id}`}>
      <div
        role="button"
        tabIndex={0}
        onClick={() => onOpen(conv.id)}
        onKeyDown={(event) => event.key === 'Enter' && onOpen(conv.id)}
        className={selected ? 'ch-req-card is-selected' : 'ch-req-card'}
      >
        <div className="ch-req-card__head">
          <ConversationAvatar kind={conv.kind} src={conv.avatar} name={title} size={40} />
          <div className="ch-row__body">
            <p className="ch-row__title" style={{ margin: 0 }}>
              {conv.kind === 'direct' && conv.peer ? (
                <StyledNick userId={conv.peer} name={title} compact />
              ) : (
                title
              )}
            </p>
            <p className="ch-thread__sub">{sub}</p>
          </div>
        </div>
        {preview && <p className="ch-req-card__preview">{preview}</p>}
        <RequestActions conv={conv} wide />
      </div>
    </ProfileScope>
  );
});

export const RequestsList = memo(function RequestsList({
  selectedId,
  onOpen,
}: {
  selectedId: string | null;
  onOpen: (convId: string) => void;
}) {
  const ids = useSlice('ui.chat_list', (l) => l?.requests ?? EMPTY_IDS, sameIds);
  const loading = useSlice('ui.chat_list', (l) => l?.loading ?? false);

  if (ids.length === 0) {
    if (loading) return <ListSkeleton rows={3} />;
    return <ListEmpty kind="requests" />;
  }

  return (
    <div data-ui="chat-requests" className="ch-vlist">
      {ids.map((id) => (
        <RequestRow key={id} id={id} selected={id === selectedId} onOpen={onOpen} />
      ))}
    </div>
  );
});
