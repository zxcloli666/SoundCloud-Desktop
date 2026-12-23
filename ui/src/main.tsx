import './ui/tokens.css';
import './styles.css';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { connect, hydrateBoot, installContextMenuGuard, installDragGuard, login } from './core';
import type {
  AuthSession,
  DesktopSettings,
  Hosts,
  LookSlice,
  Settings,
  UiRoute,
} from './core/gen/rpc';
import * as store from './core/store';
import { ErrorBoundary } from './ErrorBoundary';
import { ensureLocale } from './i18n';
import { navigate, normalizePathname, startupPath } from './router';
import { preloadLogin, preloadRoute } from './shell/lazyPages';
import { applyThemeLook } from './ui/theme';

installDragGuard();
installContextMenuGuard();

const root = createRoot(document.getElementById('root')!);

function resolveBootTarget(): { preload: Promise<unknown>; lang: Settings['language'] } {
  const core = store.get('settings.core') as Settings | undefined;
  const lang = core?.language ?? 'en';
  const auth = store.get('auth.session') as AuthSession | undefined;
  const hosts = store.get('api.hosts') as Hosts | undefined;
  if (auth && !auth.logged_in && !hosts?.offline_bypass) {
    return { preload: preloadLogin(), lang };
  }
  let target = normalizePathname(location.pathname);
  if (target === '/') {
    const saved = (store.get('ui.route') as UiRoute | undefined)?.pathname;
    const desktop = store.get('settings.desktop') as DesktopSettings | undefined;
    if (auth && !auth.logged_in && hosts?.offline_bypass) {
      target = '/offline';
    } else if (saved && saved !== '/') {
      target = saved;
    } else if (desktop) {
      target = startupPath(desktop.startup_page);
    }
    if (target !== '/') {
      navigate(target, true);
    }
  }
  return { preload: preloadRoute(target), lang };
}

async function boot() {
  const booted = hydrateBoot();
  if (booted) {
    applyThemeLook(store.get('themes.look') as LookSlice | undefined);
  } else {
    await login();
  }
  const { preload, lang } = resolveBootTarget();
  await Promise.all([ensureLocale(lang), preload]);
  if (!booted) {
    connect();
  }
  root.render(
    <ErrorBoundary>
      <App deferConnect={booted} />
    </ErrorBoundary>,
  );
}

void boot().catch((error: Error) => {
  root.render(<p className="failure">{error.message}</p>);
});
