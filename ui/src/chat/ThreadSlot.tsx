import { memo } from 'react';
import { rpc, useMobileUi } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { CloseIcon, FullscreenIcon, MiniPlayerIcon } from '../ui';
import { chatPath, useMoveToDock } from './openChat';
import { RoomDock } from './room/RoomDock';
import { ChatThread } from './thread/ChatThread';

export const PageThreadActions = memo(function PageThreadActions({ convId }: { convId: string }) {
  const t = useT();
  const mobile = useMobileUi();
  const moveToDock = useMoveToDock();
  if (mobile) return null;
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
  if (isRoom) {
    return <RoomDock variant={variant} onBack={onBack} />;
  }

  const actions = conversationId ? (
    variant === 'page' ? (
      <PageThreadActions convId={conversationId} />
    ) : (
      <DockThreadActions convId={conversationId} />
    )
  ) : null;

  return (
    <ChatThread
      conversationId={conversationId}
      variant={variant}
      onBack={onBack}
      headerActions={actions}
    />
  );
});
