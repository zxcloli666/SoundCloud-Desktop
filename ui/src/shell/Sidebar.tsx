import { memo, type ReactNode, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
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
  SearchIcon,
  SettingsIcon,
  SidebarToggleIcon,
  StarIcon,
} from '../ui';
import {
  DEFAULT_SIDEBAR_IDS,
  resolveLayoutIds,
  sidebarWidth,
  useNarrowWindow,
  useSidebarCollapsed,
} from './SidebarChrome';
import { SidebarPins } from './SidebarPins';
import { StarCard } from './StarCard';
import './Sidebar.css';

const LANGUAGES: ReadonlyArray<{ code: Language; label: string }> = [
  { code: 'en', label: 'English' },
  { code: 'ru', label: 'Русский' },
  { code: 'tr', label: 'Türkçe' },
  { code: 'ko', label: '한국어' },
  { code: 'pt', label: 'Português' },
  { code: 'es', label: 'Español' },
  { code: 'fr', label: 'Français' },
];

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
  offline: { id: 'offline', to: '/offline', label: 'navOffline', icon: <DownloadIcon size={17} /> },
};

const DEFAULT_VISIBLE_NAV = ['home', 'search', 'discover', 'library', 'chats', 'offline'] as const;

const ChatNavBadge = memo(function ChatNavBadge({ collapsed }: { collapsed: boolean }) {
  const count = useSlice('chat.badge', (b) => b?.count ?? 0);
  if (count <= 0) return null;
  if (collapsed) return <span className="sh-badge-dot" aria-hidden="true" />;
  return <span className="sh-badge-num">{count > 99 ? '99+' : count}</span>;
});

type ProfileView = { urn: string; username: string; avatar: string | null; premium: boolean };

function sameProfile(a: ProfileView | null, b: ProfileView | null): boolean {
  return (
    a === b ||
    (Boolean(a && b) &&
      a!.urn === b!.urn &&
      a!.username === b!.username &&
      a!.avatar === b!.avatar &&
      a!.premium === b!.premium)
  );
}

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
          <span className="sh-profile__text">{profile.username}</span>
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
  const sidebarLayout = useSlice('settings.desktop', (s) => s?.layouts.sidebar);
  const offline = useSlice('api.hosts', (h) => Boolean(h?.offline || h?.offlineBypass));

  const { visible, hidden } = resolveLayoutIds(
    sidebarLayout,
    DEFAULT_SIDEBAR_IDS,
    DEFAULT_VISIBLE_NAV,
  );
  const navIds = offline && !visible.includes('offline') ? [...visible, 'offline'] : visible;
  const hiddenNav = hidden
    .filter((id) => !navIds.includes(id))
    .map((id) => NAV_MAP[id])
    .filter((item): item is NavSpec => Boolean(item));

  return (
    <aside data-ui="sidebar" className="sh-sidebar" style={{ width: sidebarWidth(collapsed) }}>
      <nav className="sh-sidebar__nav">
        {navIds.map((id) => {
          const item = NAV_MAP[id];
          if (!item) return null;
          const alert = id === 'offline' && offline;
          return (
            <NavLink
              key={id}
              to={item.to}
              data-ui="nav-item"
              title={collapsed ? t(item.label) : undefined}
              className={alert ? 'sh-row nav-row is-alert' : 'sh-row nav-row'}
            >
              <span className="sh-row__icon">{item.icon}</span>
              <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label'}>
                {t(item.label)}
              </span>
              {id === 'chats' && <ChatNavBadge collapsed={collapsed} />}
            </NavLink>
          );
        })}
      </nav>

      <div data-ui="quick-access" className="sh-quick">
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
    </aside>
  );
});
