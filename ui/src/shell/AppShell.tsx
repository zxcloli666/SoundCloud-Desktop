import { lazy, memo, Suspense, useEffect, useRef, useState } from 'react';
import { BackgroundScope, bindScrollSync, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { NowPlayingBar } from '../player/NowPlayingBar';
import { PromoShowcase } from '../promo-showcase';
import { usePathname } from '../router';
import { TrackColumnsSync } from '../ui';
import { AppVideoBackground } from './AppVideoBackground';
import { AmbientGlow, CoverTint, PageGlow, WallpaperLayer } from './BackgroundLayers';
import { loginPage } from './lazyPages';
import { MobileHeader } from './MobileHeader';
import { MobileTabBar } from './MobileTabBar';
import { BackToTop, PageOutlet } from './PageOutlet';
import { ShellRuntime } from './ShellRuntime';
import { Sidebar } from './Sidebar';
import { StarsBackdrop } from './StarsBackdrop';
import { ThemeRuntime } from './ThemeRuntime';
import { Titlebar } from './Titlebar';
import { ToastHost } from './ToastHost';
import './AppShell.css';
import './MobileShell.css';

const ChatDock = lazy(() => import('../chat/ChatDock').then((m) => ({ default: m.ChatDock })));
const DeferredShellHosts = lazy(() => import('./DeferredShellHosts'));

const ScrollGuard = memo(function ScrollGuard({
  mainRef,
}: {
  mainRef: React.RefObject<HTMLElement | null>;
}) {
  const pathname = usePathname();
  const prevPathRef = useRef<string | null>(null);

  useEffect(() => {
    const main = mainRef.current;
    if (!main) return;
    if (prevPathRef.current !== null && prevPathRef.current !== pathname) {
      main.scrollTop = 0;
    }
    prevPathRef.current = pathname;
    if (pathname === '/') return;
    return bindScrollSync(main, 'pageTop', pathname);
  }, [pathname, mainRef]);

  useEffect(() => {
    const main = mainRef.current;
    if (!main) return;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let scrolling = false;
    const clear = () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      scrolling = false;
    };
    const onScroll = () => {
      scrolling = true;
      if (timer !== null) clearTimeout(timer);
      timer = setTimeout(clear, 120);
    };
    const onClickCapture = (event: MouseEvent) => {
      if (!scrolling) return;
      event.preventDefault();
      event.stopPropagation();
    };
    main.addEventListener('scroll', onScroll, { passive: true });
    main.addEventListener('click', onClickCapture, true);
    main.addEventListener('pointermove', clear, { passive: true });
    main.addEventListener('pointerdown', clear, { passive: true });
    return () => {
      main.removeEventListener('scroll', onScroll);
      main.removeEventListener('click', onClickCapture, true);
      main.removeEventListener('pointermove', clear);
      main.removeEventListener('pointerdown', clear);
      if (timer !== null) clearTimeout(timer);
    };
  }, [mainRef]);

  return null;
});

function useAfterPaint(immediate: boolean): boolean {
  const [ready, setReady] = useState(immediate);
  useEffect(() => {
    if (ready) return;
    if (immediate) {
      setReady(true);
      return;
    }
    let raf2 = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        timer = setTimeout(() => setReady(true), 50);
      });
    });
    return () => {
      cancelAnimationFrame(raf1);
      if (raf2 !== 0) cancelAnimationFrame(raf2);
      if (timer !== null) clearTimeout(timer);
    };
  }, [immediate, ready]);
  return ready;
}

export const AppShell = memo(function AppShell() {
  const pathname = usePathname();
  const mobile = useMobileUi();
  const hasWall = useSlice('wallpaper.state', (w) => Boolean(w?.url));
  const authLoaded = useSlice('auth.session', (s) => s !== undefined);
  const authenticated = useSlice('auth.session', (s) => s?.logged_in ?? false);
  const offlineBypass = useSlice('api.hosts', (h) => h?.offline_bypass ?? false);
  const deckVisible = useSlice('ui.home_layout', (l) => (l ? l.blocks.includes('river') : true));
  const immediatePanels = useSlice('ui.shell', (s) => Boolean(s?.queue_open || s?.shortcuts_open));
  const lyricsOpen = useSlice('ui.lyrics_panel', (p) => Boolean(p?.open));
  const chatDockOpen = useSlice('ui.chat_dock', (d) => Boolean(d?.dock_open));
  const hostsReady = useAfterPaint(immediatePanels || lyricsOpen || chatDockOpen);
  const showLogin = authLoaded && !authenticated && !offlineBypass;
  const loggedInShell = authLoaded && !showLogin;
  const onHome = /^\/home\/?$/.test(pathname) && deckVisible && authenticated;
  const onMoments = /^\/moments\/?$/.test(pathname);
  const onRecap = /^\/recap\/?$/.test(pathname);
  const [homePlayerVisible, setHomePlayerVisible] = useState(false);
  const hideNowPlaying = onMoments || onRecap;
  const hideHomePlayer = mobile && onHome && !homePlayerVisible;
  const deckChrome = hideNowPlaying || hideHomePlayer;
  const isChats = /^\/chats(?:\/(?!storage(?:\/|$)).*)?$/.test(pathname);
  const mainClass = [
    'sh-main',
    deckChrome && 'is-deck',
    onMoments && !hideNowPlaying && 'is-moments',
    isChats && 'is-fixed',
  ]
    .filter(Boolean)
    .join(' ');
  const mainRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!mobile || !onHome) {
      setHomePlayerVisible(false);
      return;
    }
    const main = mainRef.current;
    if (!main) return;
    let raf = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const measure = () => {
      const deck = main.querySelector<HTMLElement>('[data-ui="deck-frame"]');
      if (!deck) {
        setHomePlayerVisible(main.scrollTop > 240);
        return;
      }
      const mainRect = main.getBoundingClientRect();
      const deckRect = deck.getBoundingClientRect();
      setHomePlayerVisible(deckRect.bottom <= mainRect.top + 18);
    };
    const schedule = () => {
      if (raf !== 0) return;
      raf = requestAnimationFrame(() => {
        raf = 0;
        measure();
      });
    };
    schedule();
    timer = setTimeout(measure, 120);
    main.addEventListener('scroll', schedule, { passive: true });
    window.addEventListener('resize', schedule);
    return () => {
      main.removeEventListener('scroll', schedule);
      window.removeEventListener('resize', schedule);
      if (raf !== 0) cancelAnimationFrame(raf);
      if (timer !== null) clearTimeout(timer);
    };
  }, [mobile, onHome]);

  return (
    <div
      data-ui="app"
      data-wall={!showLogin && hasWall ? '' : undefined}
      data-mobile={mobile ? '' : undefined}
      className="sh-app"
    >
      <ThemeRuntime />
      <TrackColumnsSync />
      <ShellRuntime />

      {!authLoaded ? null : showLogin ? (
        <Suspense fallback={null}>
          <ProfileScope id="login-page">
            {(() => {
              const Login = loginPage.sync() ?? loginPage.Component;
              return <Login />;
            })()}
          </ProfileScope>
        </Suspense>
      ) : (
        <>
          <BackgroundScope.Provider value={true}>
            <div className="under-lyrics">
              <WallpaperLayer />
              <AppVideoBackground />
              <CoverTint />
              <PageGlow />
              <AmbientGlow />
              <StarsBackdrop />

              {mobile ? (
                <MobileHeader />
              ) : (
                <ProfileScope id="titlebar">
                  <Titlebar />
                </ProfileScope>
              )}

              <div className="sh-body">
                {!mobile && (
                  <ProfileScope id="sidebar">
                    <Sidebar />
                  </ProfileScope>
                )}
                <main
                  ref={mainRef}
                  data-ui="main"
                  className={mobile ? `${mainClass} is-mobile` : mainClass}
                >
                  <ScrollGuard mainRef={mainRef} />
                  <ProfileScope id="page-outlet">
                    <PageOutlet />
                  </ProfileScope>
                </main>
                {hostsReady && !mobile && (
                  <Suspense fallback={null}>
                    <ChatDock />
                  </Suspense>
                )}
                <BackToTop target={mainRef} />
              </div>
            </div>
          </BackgroundScope.Provider>

          {!hideNowPlaying && (
            <ProfileScope id="now-playing">
              <NowPlayingBar homeHidden={hideHomePlayer} />
            </ProfileScope>
          )}
          {mobile && (
            <BackgroundScope.Provider value={true}>
              <ProfileScope id="mobile-tabs">
                <MobileTabBar />
              </ProfileScope>
            </BackgroundScope.Provider>
          )}

          <ProfileScope id="promo-showcase">
            <PromoShowcase dockHidden={deckChrome} />
          </ProfileScope>
        </>
      )}

      <ProfileScope id="toast-host">
        <ToastHost />
      </ProfileScope>
      {hostsReady && (
        <Suspense fallback={null}>
          <DeferredShellHosts loggedInShell={loggedInShell} authenticated={authenticated} />
        </Suspense>
      )}
      <div id="portal-root" />
    </div>
  );
});
