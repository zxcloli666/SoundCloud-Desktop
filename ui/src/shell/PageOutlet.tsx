import { memo, type ReactNode, type RefObject, Suspense, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { type MessageKey, useT } from '../i18n';
import { goBack, navigate, type RouteMatch, startupPath, useCanGoBack, useRoute } from '../router';
import {
  ArrowUpIcon,
  ChatsIcon,
  ClockIcon,
  CompassIcon,
  DiscIcon,
  DownloadIcon,
  Empty,
  Header,
  HomeIcon,
  LibraryIcon,
  MomentsIcon,
  MusicNoteIcon,
  SearchIcon,
  SettingsIcon,
  StarIcon,
  UserIcon,
  WaveIcon,
} from '../ui';
import {
  albumPage,
  artistPage,
  chatsPage,
  discoverPage,
  homePage,
  libraryCollectionPage,
  libraryPage,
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

type RouteInfo = { titleKey: MessageKey; icon: ReactNode; detail?: string };

function infoForRoute(route: Exclude<RouteMatch, { kind: 'index' }>): RouteInfo {
  switch (route.kind) {
    case 'home':
      return { titleKey: 'navHome', icon: <HomeIcon size={20} /> };
    case 'moments':
      return { titleKey: 'navMoments', icon: <MomentsIcon size={20} /> };
    case 'search':
      return { titleKey: 'navSearch', icon: <SearchIcon size={20} /> };
    case 'library':
      return { titleKey: 'navLibrary', icon: <LibraryIcon size={20} /> };
    case 'librarySection': {
      const map: Record<string, MessageKey> = {
        history: 'quickHistory',
        likes: 'quickLikes',
        superlikes: 'quickSuperlikes',
        playlists: 'quickPlaylists',
        following: 'quickFollowing',
        stats: 'quickStats',
        dislikes: 'quickDislikes',
      };
      return {
        titleKey: map[route.section] ?? 'navLibrary',
        icon: route.section === 'history' ? <ClockIcon size={20} /> : <LibraryIcon size={20} />,
      };
    }
    case 'offline':
      return { titleKey: 'navOffline', icon: <DownloadIcon size={20} /> };
    case 'track':
      return { titleKey: 'navTrack', icon: <MusicNoteIcon size={20} />, detail: route.urn };
    case 'playlist':
      return { titleKey: 'navPlaylist', icon: <MusicNoteIcon size={20} />, detail: route.urn };
    case 'user':
      return { titleKey: 'navProfile', icon: <UserIcon size={20} />, detail: route.urn };
    case 'artist':
      return { titleKey: 'navArtist', icon: <UserIcon size={20} />, detail: route.id };
    case 'album':
      return { titleKey: 'navAlbum', icon: <DiscIcon size={20} />, detail: route.id };
    case 'discover':
      return { titleKey: 'navDiscover', icon: <CompassIcon size={20} /> };
    case 'star':
      return { titleKey: 'starTitle', icon: <StarIcon size={20} filled /> };
    case 'recap':
      return { titleKey: 'navRecap', icon: <WaveIcon size={20} /> };
    case 'settings':
      return { titleKey: 'navSettings', icon: <SettingsIcon size={20} /> };
    case 'chats':
    case 'chatStorage':
      return {
        titleKey: 'navChats',
        icon: <ChatsIcon size={20} />,
        detail: route.kind === 'chats' ? route.id : 'storage',
      };
  }
}

function renderPage(route: Exclude<RouteMatch, { kind: 'index' }>): ReactNode | null {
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
  return null;
}

export const PageOutlet = memo(function PageOutlet() {
  const t = useT();
  const route = useRoute();
  const canBack = useCanGoBack();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const offlineBypass = useSlice('api.hosts', (h) => h?.offlineBypass ?? false);
  const startup = useSlice('settings.desktop', (s) => s?.startupPage);
  const savedRoute = useSlice('ui.route', (r) => (r === undefined ? undefined : r.pathname));

  useEffect(() => {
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
  }, [loggedIn, offlineBypass, route.kind, savedRoute, startup]);

  if (!loggedIn && !offlineBypass) return null;

  if (route.kind === 'index') return null;

  const page = renderPage(route);
  if (page !== null) {
    return <Suspense fallback={null}>{page}</Suspense>;
  }

  const info = infoForRoute(route);
  const title = t(info.titleKey);

  return (
    <section data-ui="page" data-page={route.page} className="sh-page">
      <Header
        title={title}
        subtitle={info.detail}
        icon={info.icon}
        onBack={canBack ? goBack : undefined}
        backLabel={t('back')}
      />
      <div className="sh-page__body">
        <Empty
          icon={info.icon}
          title={title}
          hint={t('pageSoonHint')}
          actionLabel={t('playWave')}
          actionIcon={<WaveIcon size={14} />}
          onAction={() => void rpc('library.play_station', { station: 'wave' }).catch(() => {})}
          secondaryLabel={t('navHome')}
          onSecondary={() => navigate('/home')}
        />
      </div>
    </section>
  );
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
