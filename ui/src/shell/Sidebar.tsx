import { memo, type ReactNode, useRef, useState } from 'react';
import { ChatNavBadge } from '../chat/ChatNavBadge';
import { rpc, useSlice } from '../core';
import { type MessageKey, useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { useLayoutContextMenu } from '../player/LayoutContextMenu';
import { NavLink } from '../router';
import {
  Avatar,
  ChatsIcon,
  CheckIcon,
  CompassIcon,
  DownloadIcon,
  GlobeIcon,
  HomeIcon,
  LibraryIcon,
  Menu,
  MenuItem,
  MomentsIcon,
  PaletteIcon,
  SearchIcon,
  SettingsIcon,
  SidebarToggleIcon,
  SparklesIcon,
  StarIcon,
} from '../ui';
import { LibraryNavBadge } from './LibraryNavBadge';
import {
  EMPTY_LAYOUT_ITEMS,
  LANGUAGES,
  type ProfileView,
  sameLayoutItems,
  sameProfile,
  sidebarWidth,
  useNarrowWindow,
  useSidebarCollapsed,
} from './SidebarChrome';
import { SidebarPins } from './SidebarPins';
import { StarCard } from './StarCard';
import './Sidebar.css';

type NavSpec = { id: string; to: string; label: MessageKey; icon: ReactNode };

const NAV_MAP: Record<string, NavSpec> = {
  home: { id: 'home', to: '/home', label: 'navHome', icon: <HomeIcon size={17} /> },
  moments: { id: 'moments', to: '/moments', label: 'navMoments', icon: <MomentsIcon size={17} /> },
  search: { id: 'search', to: '/search', label: 'navSearch', icon: <SearchIcon size={17} /> },
  discover: {
    id: 'discover',
    to: '/discover',
    label: 'navDiscover',
    icon: <CompassIcon size={17} />,
  },
  library: { id: 'library', to: '/library', label: 'navLibrary', icon: <LibraryIcon size={17} /> },
  chats: { id: 'chats', to: '/chats', label: 'navChats', icon: <ChatsIcon size={17} /> },
  style: {
    id: 'style',
    to: '/star?tab=style',
    label: 'styleProfileButton',
    icon: <PaletteIcon size={17} />,
  },
  offline: { id: 'offline', to: '/offline', label: 'navOffline', icon: <DownloadIcon size={17} /> },
};

const SidebarRecapItem = memo(function SidebarRecapItem({ collapsed }: { collapsed: boolean }) {
  const t = useT();
  const windowYear = useSlice('recap.state', (s) => s?.window_year ?? null);
  if (!windowYear) return null;
  const label = `${t('navRecap')} ${windowYear}`;
  return (
    <NavLink
      to="/recap"
      data-ui="nav-item"
      title={collapsed ? label : undefined}
      className="sh-row nav-row sh-row--recap"
    >
      <span className="sh-row__icon">
        <SparklesIcon size={17} />
      </span>
      <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>{label}</span>
    </NavLink>
  );
});

const SidebarProfile = memo(function SidebarProfile({ collapsed }: { collapsed: boolean }) {
  const profile = useSlice(
    'auth.session',
    (s): ProfileView | null =>
      s?.user
        ? {
            urn: s.user.urn,
            username: s.user.username,
            avatar: s.user.avatar_url ?? null,
            premium: s.premium,
          }
        : null,
    sameProfile,
  );
  if (!profile) return null;

  return (
    <div className="sh-side__profile">
      <NavLink
        to={`/user/${encodeURIComponent(profile.urn)}`}
        data-ui="profile"
        title={collapsed ? profile.username : undefined}
        className="sh-row sh-row--sub"
      >
        <span className="sh-row__icon">
          <Avatar src={profile.avatar} alt={profile.username} size={26} />
        </span>
        <span
          className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label sh-profile__name'}
        >
          <span className="sh-profile__text">
            <StyledNick userId={profile.urn} name={profile.username} compact />
          </span>
          {profile.premium && (
            <span className="sh-profile__star" aria-hidden="true">
              <StarIcon size={11} filled />
            </span>
          )}
        </span>
      </NavLink>
    </div>
  );
});

const LanguageControl = memo(function LanguageControl({ collapsed }: { collapsed: boolean }) {
  const lang = useLang();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const currentLabel = LANGUAGES.find((item) => item.code === lang)?.label ?? 'English';

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        className="sh-row sh-row--sub"
        title={collapsed ? currentLabel : undefined}
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
      >
        <span className="sh-row__icon">
          <GlobeIcon size={16} />
        </span>
        <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
          {currentLabel}
        </span>
      </button>
      <Menu
        open={open}
        anchorRef={btnRef}
        side="right"
        align="end"
        width={176}
        onClose={() => setOpen(false)}
      >
        {LANGUAGES.map((item) => (
          <MenuItem
            key={item.code}
            label={item.label}
            active={item.code === lang}
            right={item.code === lang ? <CheckIcon size={12} /> : undefined}
            onClick={() => {
              setOpen(false);
              void rpc('settings.patch', { language: item.code }).catch(() => {});
            }}
          />
        ))}
      </Menu>
    </>
  );
});

export const Sidebar = memo(function Sidebar() {
  const t = useT();
  const collapsed = useSidebarCollapsed();
  const narrow = useNarrowWindow();
  const sidebarItems = useSlice(
    'ui.layouts',
    (l) => l?.sidebar ?? EMPTY_LAYOUT_ITEMS,
    sameLayoutItems,
  );
  const offline = useSlice('api.hosts', (h) => Boolean(h?.offline || h?.offline_bypass));
  const sidebarMenu = useLayoutContextMenu('sidebar');
  const quickMenu = useLayoutContextMenu('quick');
  const [dragging, setDragging] = useState<string | null>(null);

  const navIds = sidebarItems
    .filter((entry) => !entry.hidden || (entry.id === 'offline' && offline))
    .map((entry) => entry.id);
  const hiddenNav = sidebarItems
    .filter((entry) => entry.hidden && !(entry.id === 'offline' && offline))
    .map((entry) => NAV_MAP[entry.id])
    .filter((item): item is NavSpec => Boolean(item));

  return (
    <aside
      data-ui="sidebar"
      className="sh-sidebar"
      style={{ width: sidebarWidth(collapsed) }}
      onContextMenu={(e) => {
        if (!e.defaultPrevented) sidebarMenu.onContextMenu(e);
      }}
    >
      <nav className="sh-sidebar__nav">
        {navIds.map((id) => {
          const item = NAV_MAP[id];
          if (!item) return null;
          const alert = id === 'offline' && offline;
          return (
            <NavLink
              key={id}
              to={item.to}
              draggable
              data-ui="nav-item"
              title={collapsed ? t(item.label) : undefined}
              className={alert ? 'sh-row nav-row is-alert' : 'sh-row nav-row'}
              onDragStart={(e) => {
                e.dataTransfer.effectAllowed = 'move';
                e.dataTransfer.setData('text/plain', id);
                setDragging(id);
              }}
              onDragOver={(e) => {
                if (!dragging || dragging === id) return;
                e.preventDefault();
              }}
              onDrop={(e) => {
                e.preventDefault();
                const from = dragging ?? e.dataTransfer.getData('text/plain');
                setDragging(null);
                if (from && from !== id) {
                  void rpc('ui.appearance_layout_move', {
                    scope: 'sidebar',
                    from,
                    to: id,
                  }).catch(() => {});
                }
              }}
              onDragEnd={() => setDragging(null)}
            >
              <span className="sh-row__icon">{item.icon}</span>
              <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
                {t(item.label)}
              </span>
              {id === 'chats' && <ChatNavBadge collapsed={collapsed} />}
              {id === 'library' && <LibraryNavBadge collapsed={collapsed} />}
            </NavLink>
          );
        })}
        <SidebarRecapItem collapsed={collapsed} />
      </nav>

      <div
        data-ui="quick-access"
        className="sh-quick"
        onContextMenu={(e) => {
          quickMenu.onContextMenu(e);
        }}
      >
        <div className="sh-quick__head">
          <span className={collapsed ? 'sh-quick__rule is-visible' : 'sh-quick__rule'} />
          <span className={collapsed ? 'sh-quick__title is-hidden' : 'sh-quick__title'}>
            {t('sidebarQuickAccess')}
          </span>
        </div>
        <SidebarPins collapsed={collapsed} hiddenNav={hiddenNav} />
      </div>

      <div className="sh-side__foot">
        <div className="sh-side__star">
          <StarCard collapsed={collapsed} />
        </div>
        {!narrow && (
          <button
            type="button"
            className="sh-row sh-row--sub"
            title={collapsed ? t('navExpand') : undefined}
            onClick={() => void rpc('settings.desktop_toggle_sidebar').catch(() => {})}
          >
            <span className="sh-row__icon">
              <SidebarToggleIcon size={16} collapsed={collapsed} />
            </span>
            <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
              {t('navCollapse')}
            </span>
          </button>
        )}
        <LanguageControl collapsed={collapsed} />
        <NavLink
          to="/settings"
          data-ui="nav-item"
          title={collapsed ? t('navSettings') : undefined}
          className="sh-row sh-row--sub"
        >
          <span className="sh-row__icon">
            <SettingsIcon size={16} />
          </span>
          <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
            {t('navSettings')}
          </span>
        </NavLink>
      </div>

      <SidebarProfile collapsed={collapsed} />
      {sidebarMenu.menu}
      {quickMenu.menu}
    </aside>
  );
});
