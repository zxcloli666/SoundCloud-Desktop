import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  ArrowLeftIcon,
  ChatsIcon,
  CloseIcon,
  FullscreenIcon,
  MiniPlayerIcon,
  UserIcon,
} from '../ui';
import { ConversationAvatar, StaffMark } from './ConversationAvatar';
import { convTitle, openUserProfile } from './format';
import { HistoryLockedBanner } from './HistoryLockedBanner';
import { chatPath, useMoveToDock } from './openChat';
import { RequestBar } from './RequestsList';

export const PageThreadActions = memo(function PageThreadActions({ convId }: { convId: string }) {
  const t = useT();
  const moveToDock = useMoveToDock();
  return (
    <button
      type="button"
      title={t('chDockToDock')}
      aria-label={t('chDockToDock')}
      onClick={() => moveToDock(convId)}
      className="ch-icon-round"
    >
      <MiniPlayerIcon size={16} />
    </button>
  );
});

export const DockThreadActions = memo(function DockThreadActions({ convId }: { convId: string }) {
  const t = useT();
  return (
    <>
      <button
        type="button"
        title={t('chDockExpand')}
        aria-label={t('chDockExpand')}
        onClick={() => navigate(chatPath(convId))}
        className="ch-icon-round"
      >
        <FullscreenIcon size={15} />
      </button>
      <button
        type="button"
        title={t('chDockCloseTab')}
        aria-label={t('chDockCloseTab')}
        onClick={() => void rpc('chat.dock_close_tab', { conv: convId }).catch(() => {})}
        className="ch-icon-round"
      >
        <CloseIcon size={15} />
      </button>
    </>
  );
});

export const ThreadSlot = memo(function ThreadSlot({
  conversationId,
  variant,
  onBack,
  isRoom = false,
}: {
  conversationId: string | null;
  variant: 'page' | 'dock';
  onBack?: () => void;
  isRoom?: boolean;
}) {
  const t = useT();
  const conv = useSlice(conversationId ? `chat_conv:${conversationId}` : 'chat_conv:', (c) =>
    conversationId ? c : undefined,
  );
  const roomTitle = useSlice('ui.chat_shell', (s) => s?.roomTitle ?? null);

  useEffect(() => {
    if (!conversationId) return;
    void rpc('chat.show', {
      nav: { dock: variant === 'dock', view: 'thread', conv: conversationId },
    }).catch(() => {});
    return () => {
      void rpc('chat.show', {
        nav: { dock: variant === 'dock', view: 'list', conv: null },
      }).catch(() => {});
    };
  }, [conversationId, variant]);

  const title = isRoom ? roomTitle?.trim() || t('chRoom') : convTitle(conv, t);
  const kind = isRoom ? 'room' : (conv?.kind ?? 'direct');
  const subtitle = isRoom
    ? t('chThreadRoom')
    : kind === 'public'
      ? t('chPubOnline', { count: conv?.members ?? 0 })
      : kind === 'group'
        ? t('chThreadMembers', { count: conv?.members ?? 0 })
        : kind === 'self'
          ? t('chThreadSaved')
          : t('chThreadDirect');

  return (
    <div data-ui={isRoom ? 'chat-room' : 'chat-thread'} data-kind={kind} className="ch-thread">
      <header data-ui="chat-thread-header" className="ch-thread__head">
        {onBack && (
          <button
            type="button"
            className="ch-icon-round"
            aria-label={t('chThreadBack')}
            onClick={onBack}
          >
            <ArrowLeftIcon size={16} />
          </button>
        )}
        <ConversationAvatar kind={kind} src={conv?.avatar ?? null} name={title} size={36} />
        <div className="ch-thread__head-info">
          <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
            <h2 className="ch-thread__name">{title}</h2>
            {kind === 'public' && conv && <StaffMark role={conv.role} size={13} />}
          </div>
          <p className="ch-thread__sub">{subtitle}</p>
        </div>
        <div className="ch-thread__acts">
          {conv?.kind === 'direct' && conv.peer && (
            <button
              type="button"
              title={t('chProfile')}
              aria-label={t('chProfile')}
              onClick={() => openUserProfile(conv.peer!)}
              className="ch-icon-round"
            >
              <UserIcon size={15} />
            </button>
          )}
          {conversationId &&
            !isRoom &&
            (variant === 'page' ? (
              <PageThreadActions convId={conversationId} />
            ) : (
              <DockThreadActions convId={conversationId} />
            ))}
        </div>
      </header>
      {conv?.request && <RequestBar conv={conv} />}
      <div className="ch-thread__slot">
        <HistoryLockedBanner />
        <div className="ch-thread__stub">
          <ChatsIcon size={26} />
          <span>{t('chThreadPlaceholder')}</span>
        </div>
      </div>
    </div>
  );
});
