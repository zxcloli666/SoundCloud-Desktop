import { type MouseEvent, memo } from 'react';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import {
  goBack,
  goForward,
  navigate,
  useCanGoBack,
  useCanGoForward,
  useIsRouteActive,
} from '../router';
import {
  ChevronLeftIcon,
  ChevronRightIcon,
  CloseIcon,
  FullscreenIcon,
  HomeIcon,
  MaximizeIcon,
  MinimizeIcon,
  MiniPlayerIcon,
  MoonIcon,
  RefreshIcon,
  SafeImg,
  SunIcon,
} from '../ui';
import { ActionHistoryButton } from './ActionHistoryButton';
import { ActivityIndicator } from './ActivityIndicator';
import { GlobalSearch } from './GlobalSearch';
import { useSidebarCollapsed } from './SidebarChrome';
import './Titlebar.css';

function shouldDrag(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return true;
  return !target.closest('button, input, a, [data-ui="search"], [role="button"]');
}

function keepFocusOff(event: MouseEvent<HTMLButtonElement>) {
  event.preventDefault();
}

const Brand = memo(function Brand() {
  const collapsed = useSidebarCollapsed();
  const iconVersion = useSlice('app_icon.state', (s) => s?.version ?? 0);

  return (
    <div className="sh-brand">
      <SafeImg
        src={`/m/app_icon/current?v=${iconVersion}`}
        alt="SoundCloud"
        draggable={false}
        data-ui="brand"
        className="sh-brand__img"
        fallback={<span data-ui="brand" className="sh-brand__img" aria-hidden="true" />}
      />
      <span className={collapsed ? 'sh-brand__name is-collapsed' : 'sh-brand__name'}>
        SoundCloud
      </span>
    </div>
  );
});

const NavButtons = memo(function NavButtons() {
  const t = useT();
  const canBack = useCanGoBack();
  const canForward = useCanGoForward();
  const onHome = useIsRouteActive('/home', true);

  const reload = () => {
    void rpc('themes.mark_reload')
      .catch(() => {})
      .finally(() => window.location.reload());
  };

  return (
    <div data-ui="titlebar-navigation" className="sh-nav-btns">
      <button
        type="button"
        className="shell-btn"
        disabled={!canBack}
        aria-label={t('back')}
        title={t('back')}
        onMouseDown={keepFocusOff}
        onClick={goBack}
      >
        <ChevronLeftIcon size={16} />
      </button>
      <button
        type="button"
        className="shell-btn"
        disabled={!canForward}
        aria-label={t('forward')}
        title={t('forward')}
        onMouseDown={keepFocusOff}
        onClick={goForward}
      >
        <ChevronRightIcon size={16} />
      </button>
      <button
        type="button"
        className="shell-btn"
        aria-label={t('navHome')}
        title={t('navHome')}
        aria-current={onHome ? 'page' : undefined}
        onMouseDown={keepFocusOff}
        onClick={() => navigate('/home')}
      >
        <HomeIcon size={15} />
      </button>
      <button
        type="button"
        className="shell-btn"
        aria-label={t('reload')}
        title={t('reload')}
        onMouseDown={keepFocusOff}
        onClick={reload}
      >
        <RefreshIcon size={14} />
      </button>
    </div>
  );
});

const MiniPlayerToggle = memo(function MiniPlayerToggle() {
  const t = useT();
  const open = useSlice('miniplayer.status', (s) => s?.open ?? false);
  const disabled = useSlice('settings.desktop', (s) => s?.disable_mini_player ?? false);
  if (disabled) return null;
  const label = t('miniPlayer');

  return (
    <button
      type="button"
      data-ui="mini-player-toggle"
      className="shell-btn"
      aria-label={label}
      aria-pressed={open}
      title={label}
      onMouseDown={keepFocusOff}
      onClick={() => void rpc('miniplayer.toggle').catch(() => {})}
    >
      <MiniPlayerIcon size={15} />
    </button>
  );
});

const SchemeToggle = memo(function SchemeToggle() {
  const t = useT();
  const scheme = useSlice('themes.look', (l) => l?.scheme ?? 'dark');
  const label = t(scheme === 'dark' ? 'navLightMode' : 'navDarkMode');

  return (
    <button
      type="button"
      data-ui="scheme-toggle"
      className="shell-btn"
      aria-label={label}
      title={label}
      onMouseDown={keepFocusOff}
      onClick={() =>
        void rpc('settings.desktop_patch', {
          scheme: scheme === 'dark' ? 'white' : 'dark',
        }).catch(() => {})
      }
    >
      {scheme === 'dark' ? <SunIcon size={15} /> : <MoonIcon size={14} />}
    </button>
  );
});

const WindowControls = memo(function WindowControls() {
  const t = useT();
  const fullscreen = useSlice('window.state', (w) => w?.fullscreen ?? false);

  return (
    <div data-ui="window-controls" className="sh-win-ctrls">
      <button
        type="button"
        tabIndex={-1}
        className="sh-win-btn"
        aria-label={t('navFullscreen')}
        title={t('navFullscreen')}
        onMouseDown={keepFocusOff}
        onClick={(e) => {
          e.currentTarget.blur();
          void rpc('window.set_fullscreen', { fullscreen: !fullscreen }).catch(() => {});
        }}
      >
        <FullscreenIcon size={13} />
      </button>
      <button
        type="button"
        tabIndex={-1}
        className="sh-win-btn"
        aria-label={t('navMinimize')}
        title={t('navMinimize')}
        onMouseDown={keepFocusOff}
        onClick={(e) => {
          e.currentTarget.blur();
          void rpc('window.minimize').catch(() => {});
        }}
      >
        <MinimizeIcon size={14} />
      </button>
      <button
        type="button"
        tabIndex={-1}
        className="sh-win-btn"
        aria-label={t('navMaximize')}
        title={t('navMaximize')}
        onMouseDown={keepFocusOff}
        onClick={(e) => {
          e.currentTarget.blur();
          void rpc('window.toggle_maximize').catch(() => {});
        }}
      >
        <MaximizeIcon size={12} />
      </button>
      <button
        type="button"
        tabIndex={-1}
        className="sh-win-btn is-danger"
        aria-label={t('close')}
        title={t('close')}
        onMouseDown={keepFocusOff}
        onClick={(e) => {
          e.currentTarget.blur();
          void rpc('window.close').catch(() => {});
        }}
      >
        <CloseIcon size={12} />
      </button>
    </div>
  );
});

export const Titlebar = memo(function Titlebar() {
  const onMouseDown = (event: MouseEvent<HTMLElement>) => {
    if (event.button === 0 && event.detail === 1 && shouldDrag(event.target)) {
      void rpc('window.start_drag').catch(() => {});
    }
  };

  const onDoubleClick = (event: MouseEvent<HTMLElement>) => {
    if (shouldDrag(event.target)) {
      void rpc('window.toggle_maximize').catch(() => {});
    }
  };

  return (
    <header
      data-ui="titlebar"
      className="sh-titlebar"
      onMouseDown={onMouseDown}
      onDoubleClick={onDoubleClick}
    >
      <div className="sh-titlebar__left">
        <Brand />
        <NavButtons />
      </div>
      <div className="sh-titlebar__center">
        <GlobalSearch />
      </div>
      <div className="sh-titlebar__right">
        <ProfileScope id="activity-indicator">
          <ActivityIndicator />
        </ProfileScope>
        <ActionHistoryButton />
        <MiniPlayerToggle />
        <SchemeToggle />
        <WindowControls />
      </div>
    </header>
  );
});
