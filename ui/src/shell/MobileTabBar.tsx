import { memo, type ReactNode } from 'react';
import { unreadLabel } from '../chat/format';
import { useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { NavLink } from '../router';
import { ChatsIcon, CompassIcon, HomeIcon, LibraryIcon, MomentsIcon } from '../ui';
import { EMPTY_LAYOUT_ITEMS, sameLayoutItems } from './SidebarChrome';
import './MobileTabBar.css';

type TabSpec = { to: string; label: MessageKey; icon: ReactNode };

const TAB_MAP: Record<string, TabSpec> = {
  home: { to: '/home', label: 'navHome', icon: <HomeIcon size={20} /> },
  moments: { to: '/moments', label: 'navMoments', icon: <MomentsIcon size={20} /> },
  discover: { to: '/discover', label: 'navDiscover', icon: <CompassIcon size={20} /> },
  library: { to: '/library', label: 'navLibrary', icon: <LibraryIcon size={20} /> },
  chats: { to: '/chats', label: 'navChats', icon: <ChatsIcon size={20} /> },
};

const DEFAULT_TABS = ['home', 'moments', 'discover', 'chats', 'library'] as const;

function libraryLast(ids: readonly string[]): string[] {
  const rest = ids.filter((id) => id !== 'library');
  if (ids.includes('library')) rest.push('library');
  return rest;
}

function tabIds(items: readonly { id: string; hidden: boolean }[]): string[] {
  if (items.length === 0) return [...DEFAULT_TABS];
  const visible = items.filter((item) => !item.hidden && TAB_MAP[item.id]).map((item) => item.id);
  if (visible.length > 0) return libraryLast(visible);
  return [...DEFAULT_TABS];
}

const ChatTabBadge = memo(function ChatTabBadge() {
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const count = useSlice('ui.chat_badge', (b) => b?.count ?? 0);
  const mention = useSlice('ui.chat_badge', (b) => b?.mention ?? false);
  if (count <= 0 && !mention) return null;
  const label = mention ? '@' : unreadLabel(count);
  const glow = perf === 'beauty' ? '0 0 12px var(--color-accent-glow)' : undefined;
  return (
    <span data-ui="chat-badge" className="m-tab__badge" style={{ boxShadow: glow }}>
      {label}
    </span>
  );
});

const LibraryTabBadge = memo(function LibraryTabBadge() {
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const count = useSlice('ui.library_badge', (b) => b?.count ?? 0);
  const label = useSlice('ui.library_badge', (b) => b?.label ?? null);
  if (count <= 0) return null;
  const glow = perf === 'beauty' ? '0 0 12px var(--color-accent-glow)' : undefined;
  return (
    <span data-ui="library-badge" className="m-tab__badge" style={{ boxShadow: glow }}>
      {label ?? count}
    </span>
  );
});

export const MobileTabBar = memo(function MobileTabBar() {
  const t = useT();
  const items = useSlice('ui.layouts', (l) => l?.sidebar ?? EMPTY_LAYOUT_ITEMS, sameLayoutItems);
  const ids = tabIds(items);

  return (
    <nav data-ui="mobile-tabbar" className="m-tabbar" aria-label={t('navHome')}>
      {ids.map((id) => {
        const tab = TAB_MAP[id];
        if (!tab) return null;
        return (
          <NavLink key={id} to={tab.to} data-ui="mobile-tab" className="m-tab">
            <span className="m-tab__icon">
              {tab.icon}
              {id === 'chats' && <ChatTabBadge />}
              {id === 'library' && <LibraryTabBadge />}
            </span>
            <span className="m-tab__label">{t(tab.label)}</span>
          </NavLink>
        );
      })}
    </nav>
  );
});
