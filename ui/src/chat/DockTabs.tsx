import { memo, type ReactNode } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import { useT } from '../i18n';
import { ChatsIcon, CloseIcon, MessageCircleIcon, RadioIcon } from '../ui';
import { ConversationAvatar } from './ConversationAvatar';
import { convTitle } from './format';
import { DOCK_LIST, DOCK_ROOM } from './openChat';

const EMPTY_TABS: ReadonlyArray<string> = [];

function sameTabs(a: ReadonlyArray<string>, b: ReadonlyArray<string>): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

function Puck({
  active,
  label,
  dot,
  onClick,
  children,
}: {
  active: boolean;
  label: string;
  dot: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={active}
      onClick={onClick}
      className={active ? 'ch-puck is-active' : 'ch-puck'}
    >
      {children}
      {dot && !active && <span className="ch-puck__dot" />}
    </button>
  );
}

const ChatTab = memo(function ChatTab({ id, active }: { id: string; active: boolean }) {
  const t = useT();
  const conv = useSlice(`chat_conv:${id}`, (c) => c);
  const title = convTitle(conv, t);

  const show = () => void rpc('chat.dock_show', { view: id }).catch(() => {});
  const close = () => void rpc('chat.dock_close_tab', { conv: id }).catch(() => {});

  return (
    <div className="ch-tab-wrap">
      <button
        type="button"
        title={title}
        aria-label={title}
        aria-pressed={active}
        onClick={show}
        onAuxClick={(event) => event.button === 1 && close()}
        className={active ? 'ch-puck is-active' : 'ch-puck'}
      >
        <span className="ch-puck__face">
          {conv ? (
            <ConversationAvatar id={id} kind={conv.kind} src={conv.avatar} name={title} size={36} />
          ) : (
            <MessageCircleIcon size={15} />
          )}
        </span>
        {conv && conv.unread > 0 && !active && <span className="ch-puck__dot" />}
      </button>
      <button
        type="button"
        aria-label={t('chDockCloseTab')}
        onClick={close}
        className="ch-tab-close"
      >
        <CloseIcon size={9} />
      </button>
    </div>
  );
});

export const DockTabs = memo(function DockTabs() {
  const t = useT();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const tabs = useSlice('ui.chat_dock', (d) => d?.tabs ?? EMPTY_TABS, sameTabs);
  const active = useSlice('ui.chat_dock', (d) => d?.active ?? DOCK_LIST);
  const roomCode = useSlice('ui.chat_shell', (s) => s?.room_code ?? null);
  const roomTitle = useSlice('ui.chat_shell', (s) => s?.room_title ?? null);
  const roomUnread = useSlice('ui.chat_shell', (s) => (s?.room_unread ?? 0) > 0);
  const hasUnread = useSlice('ui.chat_badge', (b) => (b?.count ?? 0) > 0);

  const show = (view: string) => void rpc('chat.dock_show', { view }).catch(() => {});
  const closeDock = () => void rpc('chat.dock_open', { open: false }).catch(() => {});
  const pulse = visible && perf === 'beauty';

  return (
    <div data-ui="chat-dock-tabs" className="ch-dock-tabs">
      <Puck
        active={active === DOCK_LIST}
        label={t('chDockList')}
        dot={hasUnread}
        onClick={() => show(DOCK_LIST)}
      >
        <ChatsIcon size={16} />
      </Puck>
      {roomCode && (
        <Puck
          active={active === DOCK_ROOM}
          label={roomTitle?.trim() || t('chRoom')}
          dot={roomUnread}
          onClick={() => show(DOCK_ROOM)}
        >
          {pulse && <span aria-hidden="true" className="ch-puck__pulse" />}
          <RadioIcon size={16} />
        </Puck>
      )}
      {tabs.length > 0 && <span className="ch-dock-tabs__sep" />}
      {tabs.map((id) => (
        <ChatTab key={id} id={id} active={active === id} />
      ))}
      <span className="ch-dock-tabs__spacer" />
      <button
        type="button"
        title={t('chDockClose')}
        aria-label={t('chDockClose')}
        onClick={closeDock}
        className="ch-icon-round"
      >
        <CloseIcon size={15} />
      </button>
    </div>
  );
});
