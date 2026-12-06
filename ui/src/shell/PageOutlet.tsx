import { memo, type ReactNode, type RefObject, useEffect, useState } from 'react';
import { AlbumPage } from '../album';
import { rpc, useSlice } from '../core';
import { DiscoverPage } from '../discover';
import { HomePage } from '../home';
import { type MessageKey, useT } from '../i18n';
import { LibraryCollectionPage, LibraryPage } from '../library';
import { MomentsPage } from '../moments';
import { OfflineEntryCard, OfflinePage } from '../offline';
import { ArtistPage, UserPage } from '../people';
import { PlaylistPage } from '../playlist';
import { RecapPage } from '../recap';
import { goBack, navigate, type RouteMatch, startupPath, useCanGoBack, useRoute } from '../router';
import { SearchPage } from '../search';
import { SettingsPage } from '../settings';
import { TrackPage } from '../track';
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

export const PageOutlet = memo(function PageOutlet() {
  const t = useT();
  const route = useRoute();
  const canBack = useCanGoBack();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? true);
  const offlineBypass = useSlice('api.hosts', (h) => h?.offlineBypass ?? false);
  const startup = useSlice('settings.desktop', (s) => s?.startupPage);

  useEffect(() => {
    if (!loggedIn && offlineBypass) {
      if (route.kind !== 'offline' && route.kind !== 'settings') {
        navigate('/offline', true);
      }
      return;
    }
    if (route.kind === 'index') {
      navigate(startupPath(startup), true);
    }
  }, [loggedIn, offlineBypass, route.kind, startup]);

  if (!loggedIn && !offlineBypass) {
    return (
      <section data-ui="page" data-page="login" className="sh-page">
        <Empty
          icon={<UserIcon size={24} />}
          title={t('signInPrompt')}
          hint={t('signInSub')}
          actionLabel={t('signIn')}
          onAction={() =>
            void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
          }
        />
        <OfflineEntryCard />
      </section>
    );
  }

  if (route.kind === 'index') return null;

  if (route.kind === 'home') return <HomePage />;
  if (route.kind === 'discover') return <DiscoverPage />;
  if (route.kind === 'moments') return <MomentsPage />;
  if (route.kind === 'recap') return <RecapPage />;
  if (route.kind === 'search') return <SearchPage />;
  if (route.kind === 'library') return <LibraryPage />;
  if (route.kind === 'librarySection') {
    return <LibraryCollectionPage section={route.section} />;
  }
  if (route.kind === 'offline') {
    return <OfflinePage initialSection={route.section} initialScope={route.collection} />;
  }
  if (route.kind === 'playlist') return <PlaylistPage urn={route.urn} />;
  if (route.kind === 'album') return <AlbumPage id={route.id} />;
  if (route.kind === 'track') return <TrackPage urn={route.urn} />;
  if (route.kind === 'settings') return <SettingsPage />;
  if (route.kind === 'artist') return <ArtistPage id={route.id} />;
  if (route.kind === 'user') return <UserPage urn={route.urn} />;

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
    onScroll();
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
