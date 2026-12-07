import { memo, useEffect, useRef } from 'react';
import { LoginPage, SessionRecoveryModal } from '../auth';
import { ChatDock } from '../chat';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { HostStatusBanner, HostStatusModal } from '../host-status';
import { ImportHost } from '../import';
import { LyricsPanel } from '../lyrics';
import { TrackContextMenuHost } from '../menu';
import { MobileLinkHost } from '../mobile-link';
import { NetCheckModal } from '../net-check';
import { NewsToast, OpenerOfferModal } from '../news';
import { DropImportOverlay } from '../offline';
import { NowPlayingBar } from '../player/NowPlayingBar';
import { PlaylistPickerModal } from '../playlist';
import { usePathname } from '../router';
import { SelectionBar } from '../selection';
import { SoundConsole } from '../sound';
import { StarMomentsHost } from '../star-moments';
import { TogetherHost } from '../together';
import { TrackColumnsSync } from '../ui';
import { UpdateChecker } from '../update';
import { UploadTrackDialog } from '../upload';
import { VoiceHost } from '../voice';
import { AmbientGlow, PageGlow, WallpaperLayer } from './BackgroundLayers';
import { BackToTop, PageOutlet } from './PageOutlet';
import {
  ClosePromptModal,
  KeybindingsModal,
  QueueDrawer,
  ThemeTryBar,
  ToastHost,
} from './ShellHosts';
import { ShellRuntime } from './ShellRuntime';
import { Sidebar } from './Sidebar';
import { ThemeRuntime } from './ThemeRuntime';
import { Titlebar } from './Titlebar';
import './AppShell.css';

const ScrollGuard = memo(function ScrollGuard({
  mainRef,
}: {
  mainRef: React.RefObject<HTMLElement | null>;
}) {
  const pathname = usePathname();

  useEffect(() => {
    void pathname;
    if (mainRef.current) mainRef.current.scrollTop = 0;
  }, [pathname, mainRef]);

  useEffect(() => {
    const main = mainRef.current;
    if (!main) return;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const clear = () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      if (main.hasAttribute('data-scrolling')) main.removeAttribute('data-scrolling');
    };
    const onScroll = () => {
      if (!main.hasAttribute('data-scrolling')) main.setAttribute('data-scrolling', '1');
      if (timer !== null) clearTimeout(timer);
      timer = setTimeout(clear, 120);
    };
    main.addEventListener('scroll', onScroll, { passive: true });
    main.addEventListener('pointermove', clear, { passive: true });
    main.addEventListener('pointerdown', clear, { passive: true });
    return () => {
      main.removeEventListener('scroll', onScroll);
      main.removeEventListener('pointermove', clear);
      main.removeEventListener('pointerdown', clear);
      if (timer !== null) clearTimeout(timer);
    };
  }, [mainRef]);

  return null;
});

export const AppShell = memo(function AppShell() {
  const pathname = usePathname();
  const hasWall = useSlice('wallpaper.state', (w) => Boolean(w?.url));
  const authLoaded = useSlice('auth.session', (s) => s !== undefined);
  const authenticated = useSlice('auth.session', (s) => s?.loggedIn ?? false);
  const offlineBypass = useSlice('api.hosts', (h) => h?.offlineBypass ?? false);
  const deckVisible = useSlice('ui.home_layout', (l) => (l ? l.blocks.includes('river') : true));
  const showLogin = authLoaded && !authenticated && !offlineBypass;
  const onHome = /^\/home\/?$/.test(pathname) && deckVisible && authenticated;
  const hideNowPlaying = onHome || /^\/moments\/?$/.test(pathname);
  const mainRef = useRef<HTMLElement | null>(null);

  return (
    <div data-ui="app" data-wall={!showLogin && hasWall ? '' : undefined} className="sh-app">
      <ThemeRuntime />
      <TrackColumnsSync />
      <ShellRuntime />

      {!authLoaded ? null : showLogin ? (
        <ProfileScope id="login-page">
          <LoginPage />
        </ProfileScope>
      ) : (
        <>
          <div className="under-lyrics">
            <WallpaperLayer />
            <PageGlow />
            <AmbientGlow />

            <ProfileScope id="titlebar">
              <Titlebar />
            </ProfileScope>

            <div className="sh-body">
              <ProfileScope id="sidebar">
                <Sidebar />
              </ProfileScope>
              <main
                ref={mainRef}
                data-ui="main"
                className={hideNowPlaying ? 'sh-main is-deck' : 'sh-main'}
              >
                <ScrollGuard mainRef={mainRef} />
                <ProfileScope id="page-outlet">
                  <PageOutlet />
                </ProfileScope>
              </main>
              <ChatDock />
              <BackToTop target={mainRef} />
            </div>
          </div>

          {!hideNowPlaying && (
            <ProfileScope id="now-playing">
              <NowPlayingBar />
            </ProfileScope>
          )}

          <ProfileScope id="lyrics-panel">
            <LyricsPanel />
          </ProfileScope>
          <ProfileScope id="queue-drawer">
            <QueueDrawer />
          </ProfileScope>
          <SelectionBar />
          <TrackContextMenuHost />
          <ThemeTryBar />
          <KeybindingsModal />
          <PlaylistPickerModal />
          <SoundConsole />
          <TogetherHost />
          <VoiceHost />
          <MobileLinkHost />
          <DropImportOverlay />
          <ProfileScope id="star-moments">
            <StarMomentsHost />
          </ProfileScope>
          <ImportHost />
          <UploadTrackDialog />
          {authenticated && <NewsToast />}
        </>
      )}

      <ProfileScope id="toast-host">
        <ToastHost />
      </ProfileScope>
      <ClosePromptModal />
      <OpenerOfferModal />
      <SessionRecoveryModal />
      <UpdateChecker />
      <HostStatusModal />
      <ProfileScope id="host-banner">
        <HostStatusBanner />
      </ProfileScope>
      <NetCheckModal />
      <div id="portal-root" />
    </div>
  );
});
