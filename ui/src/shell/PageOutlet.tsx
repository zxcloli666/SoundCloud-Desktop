import { memo, type ReactNode, type RefObject, Suspense, useEffect, useState } from 'react';
import { useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate, type RouteMatch, startupPath, useRoute } from '../router';
import { ArrowUpIcon } from '../ui';
import {
  albumPage,
  artistPage,
  chatStoragePage,
  chatsPage,
  discoverPage,
  homePage,
  libraryCollectionPage,
  libraryPage,
  libraryReleasesPage,
  momentsPage,
  offlinePage,
  playlistPage,
  recapPage,
  searchPage,
  settingsPage,
  starPage,
  trackPage,
  userPage,
} from './lazyPages';
import './PageOutlet.css';

function renderPage(route: Exclude<RouteMatch, { kind: 'index' }>): ReactNode {
  if (route.kind === 'home') {
    const C = homePage.sync() ?? homePage.Component;
    return <C />;
  }
  if (route.kind === 'discover') {
    const C = discoverPage.sync() ?? discoverPage.Component;
    return <C />;
  }
  if (route.kind === 'moments') {
    const C = momentsPage.sync() ?? momentsPage.Component;
    return <C />;
  }
  if (route.kind === 'recap') {
    const C = recapPage.sync() ?? recapPage.Component;
    return <C />;
  }
  if (route.kind === 'search') {
    const C = searchPage.sync() ?? searchPage.Component;
    return <C />;
  }
  if (route.kind === 'library') {
    const C = libraryPage.sync() ?? libraryPage.Component;
    return <C />;
  }
  if (route.kind === 'libraryReleases') {
    const C = libraryReleasesPage.sync() ?? libraryReleasesPage.Component;
    return <C />;
  }
  if (route.kind === 'librarySection') {
    const C = libraryCollectionPage.sync() ?? libraryCollectionPage.Component;
    return <C section={route.section} />;
  }
  if (route.kind === 'offline') {
    const C = offlinePage.sync() ?? offlinePage.Component;
    return <C initialSection={route.section} initialScope={route.collection} />;
  }
  if (route.kind === 'playlist') {
    const C = playlistPage.sync() ?? playlistPage.Component;
    return <C urn={route.urn} />;
  }
  if (route.kind === 'album') {
    const C = albumPage.sync() ?? albumPage.Component;
    return <C id={route.id} />;
  }
  if (route.kind === 'track') {
    const C = trackPage.sync() ?? trackPage.Component;
    return <C urn={route.urn} />;
  }
  if (route.kind === 'settings') {
    const C = settingsPage.sync() ?? settingsPage.Component;
    return <C />;
  }
  if (route.kind === 'star') {
    const C = starPage.sync() ?? starPage.Component;
    return <C />;
  }
  if (route.kind === 'artist') {
    const C = artistPage.sync() ?? artistPage.Component;
    return <C id={route.id} />;
  }
  if (route.kind === 'user') {
    const C = userPage.sync() ?? userPage.Component;
    return <C urn={route.urn} />;
  }
  if (route.kind === 'chats') {
    const C = chatsPage.sync() ?? chatsPage.Component;
    return <C selectedId={route.id} />;
  }
  if (route.kind === 'chatStorage') {
    const C = chatStoragePage.sync() ?? chatStoragePage.Component;
    return <C />;
  }
  const exhaustive: never = route;
  return exhaustive;
}

export const PageOutlet = memo(function PageOutlet() {
  const route = useRoute();
  const caps = useCapabilities();
  const loggedIn = useSlice('auth.session', (s) => s?.logged_in ?? true);
  const offlineBypass = useSlice('api.hosts', (h) => h?.offline_bypass ?? false);
  const startup = useSlice('settings.desktop', (s) => s?.startup_page);
  const savedRoute = useSlice('ui.route', (r) => (r === undefined ? undefined : r.pathname));

  useEffect(() => {
    if (route.kind === 'star' && !caps.payments) {
      navigate('/home', true);
      return;
    }
    if (!loggedIn && offlineBypass) {
      if (route.kind !== 'offline' && route.kind !== 'settings') {
        navigate('/offline', true);
      }
      return;
    }
    if (route.kind === 'index') {
      if (savedRoute === undefined) return;
      const target = savedRoute && savedRoute !== '/' ? savedRoute : startupPath(startup);
      navigate(target, true);
    }
  }, [loggedIn, offlineBypass, route.kind, savedRoute, startup, caps.payments]);

  if (route.kind === 'star' && !caps.payments) return null;
  if (!loggedIn && !offlineBypass) return null;

  if (!loggedIn && offlineBypass && route.kind !== 'offline' && route.kind !== 'settings') {
    return null;
  }

  if (route.kind === 'index') return null;

  return <Suspense fallback={null}>{renderPage(route)}</Suspense>;
});

export const BackToTop = memo(function BackToTop({
  target,
}: {
  target: RefObject<HTMLElement | null>;
}) {
  const t = useT();
  const [shown, setShown] = useState(false);

  useEffect(() => {
    const el = target.current;
    if (!el) return;
    const onScroll = () => {
      const next = el.scrollTop > el.clientHeight * 1.5;
      setShown((prev) => (prev === next ? prev : next));
    };
    el.addEventListener('scroll', onScroll, { passive: true });
    return () => el.removeEventListener('scroll', onScroll);
  }, [target]);

  return (
    <button
      type="button"
      data-ui="back-to-top"
      aria-label={t('backToTop')}
      title={t('backToTop')}
      tabIndex={shown ? 0 : -1}
      className={shown ? 'sh-top-btn is-shown' : 'sh-top-btn'}
      onClick={() => target.current?.scrollTo({ top: 0, behavior: 'smooth' })}
    >
      <ArrowUpIcon size={16} />
    </button>
  );
});
