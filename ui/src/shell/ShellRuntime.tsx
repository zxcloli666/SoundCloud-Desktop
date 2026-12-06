import { memo, useEffect } from 'react';
import { onEvent, rpc } from '../core';
import type {
  NewsNavigate,
  OpenRouteArgs,
  PlayerClock,
  PlayerDeck,
  PlayerNow,
  UiRoute,
  WindowState,
} from '../core/gen/rpc';
import * as store from '../core/store';
import { navigate, routeFromNews, routeFromTray, usePathname } from '../router';
import { extrapolatePosition } from '../ui';

function isEditable(el: EventTarget | null): boolean {
  return (
    el instanceof HTMLInputElement ||
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLElement && el.isContentEditable)
  );
}

export const ShellRuntime = memo(function ShellRuntime() {
  const pathname = usePathname();

  useEffect(() => {
    const current = store.get('ui.route') as UiRoute | undefined;
    const settingsSection = pathname === '/settings' ? (current?.settingsSection ?? null) : null;
    void rpc('ui.set_route', { pathname, settingsSection }).catch(() => {});
  }, [pathname]);

  useEffect(() => {
    const offTray = onEvent('tray.navigate', (payload) => {
      const arg = payload as OpenRouteArgs | null;
      if (arg?.route) navigate(routeFromTray(arg.route));
    });
    const offNews = onEvent('news.navigate', (payload) => {
      const nav = payload as NewsNavigate | null;
      if (!nav) return;
      if (nav.kind === 'room' || nav.kind === 'roomsOpen') {
        return;
      }
      navigate(routeFromNews(nav));
    });
    return () => {
      offTray();
      offNews();
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const code = event.code;
      const mod = event.ctrlKey || event.metaKey;

      if (mod && event.altKey && event.shiftKey && code === 'KeyC') {
        event.preventDefault();
        void rpc('themes.panic_toggle').catch(() => {});
        return;
      }
      if (mod && (event.key === '/' || code === 'Slash')) {
        event.preventDefault();
        void rpc('ui.toggle_shortcuts').catch(() => {});
        return;
      }
      if (mod && code === 'KeyK') {
        event.preventDefault();
        document.getElementById('global-search-input')?.focus();
        return;
      }
      if (code === 'F11' && !event.repeat) {
        event.preventDefault();
        const win = store.get('window.state') as WindowState | undefined;
        void rpc('window.set_fullscreen', { fullscreen: !(win?.fullscreen ?? false) }).catch(
          () => {},
        );
        return;
      }

      if (isEditable(event.target) || event.defaultPrevented) return;

      if ((event.key === '/' || code === 'Slash') && !mod) {
        event.preventDefault();
        document.getElementById('global-search-input')?.focus();
        return;
      }

      if (mod || event.altKey) return;

      switch (code) {
        case 'Space':
          if (event.target instanceof HTMLButtonElement) return;
          event.preventDefault();
          void rpc('player.toggle').catch(() => {});
          break;
        case 'KeyK':
          event.preventDefault();
          void rpc('player.toggle').catch(() => {});
          break;
        case 'ArrowLeft':
        case 'ArrowRight': {
          const role =
            event.target instanceof HTMLElement ? event.target.getAttribute('role') : null;
          if (role === 'slider' || role === 'radio' || role === 'tab') {
            return;
          }
          const clock = store.get('player.clock') as PlayerClock | undefined;
          const deck = store.get('player.deck') as PlayerDeck | undefined;
          const dur = deck?.duration ?? 0;
          if (dur <= 0) return;
          event.preventDefault();
          const step = event.shiftKey ? 15 : 5;
          const pos = extrapolatePosition(clock, dur);
          const next = Math.max(0, Math.min(dur, pos + (code === 'ArrowRight' ? step : -step)));
          void rpc('player.seek', { pos: next }).catch(() => {});
          break;
        }
        case 'ArrowUp':
        case 'ArrowDown': {
          const role =
            event.target instanceof HTMLElement ? event.target.getAttribute('role') : null;
          if (role === 'slider' || role === 'radio' || role === 'tab') {
            return;
          }
          event.preventDefault();
          const now = store.get('player.now') as PlayerNow | undefined;
          const step = event.shiftKey ? 1 : 5;
          const next = Math.max(
            0,
            Math.min(150, (now?.volume ?? 100) + (code === 'ArrowUp' ? step : -step)),
          );
          void rpc('player.set_volume', { volume: next }).catch(() => {});
          break;
        }
        case 'KeyM':
          void rpc('player.toggle_mute').catch(() => {});
          break;
        case 'KeyN':
          void rpc('player.next').catch(() => {});
          break;
        case 'KeyP':
          void rpc('player.prev').catch(() => {});
          break;
        case 'KeyS':
          void rpc('player.toggle_shuffle').catch(() => {});
          break;
        case 'KeyR':
          void rpc('player.toggle_repeat').catch(() => {});
          break;
        case 'KeyB': {
          const clock = store.get('player.clock') as PlayerClock | undefined;
          const deck = store.get('player.deck') as PlayerDeck | undefined;
          const pos = extrapolatePosition(clock, deck?.duration ?? 0);
          void rpc('player.ab_cycle', { pos }).catch(() => {});
          break;
        }
        case 'KeyQ':
          void rpc('ui.toggle_queue').catch(() => {});
          break;
        case 'KeyL':
          void rpc('ui.toggle_lyrics').catch(() => {});
          break;
        case 'BracketLeft':
          void rpc('settings.desktop_toggle_sidebar').catch(() => {});
          break;
        case 'Escape':
          void rpc('ui.close_overlay').catch(() => {});
          break;
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  return null;
});
