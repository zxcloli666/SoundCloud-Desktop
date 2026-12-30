import { memo, useEffect, useRef } from 'react';
import { routeKeyToDock } from '../chat/dockFocus';
import { getCapabilities, onEvent, rpc, watchSlice } from '../core';
import type {
  HotkeysStatus,
  LyricsNotice,
  PlayerClock,
  PlayerDeck,
  PlayerNow,
  ScaleStep,
  UiRoute,
  WindowState,
} from '../core/gen/rpc';
import * as store from '../core/store';
import { activeSyncedLyricsUrn } from '../lyrics/marks';
import { navigate, usePathname } from '../router';
import { openSettings } from '../settings';
import { openStar } from '../star';
import { extrapolatePosition } from '../ui';
import { startPerfProbe } from './perfProbe';

const WHEEL_NOTCH = 40;
const WHEEL_IDLE_MS = 220;

function isEditable(el: EventTarget | null): boolean {
  return (
    el instanceof HTMLInputElement ||
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLElement && el.isContentEditable)
  );
}

function hotkeysSuspended(): boolean {
  const status = store.get('hotkeys.status') as HotkeysStatus | undefined;
  return status?.suspended ?? false;
}

function stepScale(action: ScaleStep) {
  if (!getCapabilities().desktop_layout) return;
  void rpc('settings.desktop_step_scale', { action }).catch(() => {});
}

export const ShellRuntime = memo(function ShellRuntime() {
  const pathname = usePathname();
  const pathnameRef = useRef(pathname);
  pathnameRef.current = pathname;

  useEffect(() => {
    if (pathname === '/') return;
    const current = store.get('ui.route') as { pathname?: string } | undefined;
    if (current?.pathname === pathname) return;
    void rpc('ui.set_route', { pathname }).catch(() => {});
  }, [pathname]);

  useEffect(() => {
    let stop: (() => void) | null = null;
    let raf2 = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const raf1 = requestAnimationFrame(() => {
      raf2 = requestAnimationFrame(() => {
        timer = setTimeout(() => {
          stop = startPerfProbe();
        }, 50);
      });
    });
    return () => {
      cancelAnimationFrame(raf1);
      if (raf2 !== 0) cancelAnimationFrame(raf2);
      if (timer !== null) clearTimeout(timer);
      stop?.();
    };
  }, []);

  useEffect(() => {
    const syncFavicon = (version: number) => {
      let link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
      if (!link) {
        link = document.createElement('link');
        link.rel = 'icon';
        link.type = 'image/png';
        document.head.appendChild(link);
      }
      const href = `/m/app_icon/current?v=${version}`;
      if (link.getAttribute('href') !== href) {
        link.href = href;
      }
    };
    const initial = store.get('app_icon.state') as { version?: number } | undefined;
    if (initial) syncFavicon(initial.version ?? 0);
    return watchSlice('app_icon.state', (state) => {
      if (state) syncFavicon(state.version ?? 0);
    });
  }, []);

  useEffect(() => {
    let seenNav = (store.get('ui.route') as UiRoute | undefined)?.nav ?? 0;
    return watchSlice('ui.route', (route) => {
      if (!route || route.nav <= seenNav) return;
      seenNav = route.nav;
      if (!route.pathname || route.pathname === '/') return;
      if (route.pathname === '/settings' && route.settings_section) {
        openSettings(route.settings_section);
      } else if (route.pathname !== pathnameRef.current) {
        navigate(route.pathname);
      }
    });
  }, []);

  useEffect(() => {
    let wheelArmed = false;
    let wheelAcc = 0;
    let wheelTimer = 0;

    const resetWheel = () => {
      wheelAcc = 0;
      if (wheelTimer !== 0) {
        window.clearTimeout(wheelTimer);
        wheelTimer = 0;
      }
    };

    const onWheel = (event: WheelEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey || hotkeysSuspended()) return;
      event.preventDefault();
      const delta =
        event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? event.deltaY : event.deltaY * 40;
      wheelAcc += delta;
      if (wheelTimer !== 0) window.clearTimeout(wheelTimer);
      wheelTimer = window.setTimeout(resetWheel, WHEEL_IDLE_MS);
      if (Math.abs(wheelAcc) >= WHEEL_NOTCH) {
        const action: ScaleStep = wheelAcc < 0 ? 'in' : 'out';
        wheelAcc = 0;
        stepScale(action);
      }
    };

    const armWheel = (on: boolean) => {
      if (wheelArmed === on) return;
      wheelArmed = on;
      if (on) {
        window.addEventListener('wheel', onWheel, { passive: false });
      } else {
        window.removeEventListener('wheel', onWheel);
        resetWheel();
      }
    };

    const onZoomCapture = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey) armWheel(true);
      if (!(event.ctrlKey || event.metaKey) || event.altKey || hotkeysSuspended()) return;
      const code = event.code;
      if (code === 'Equal' || code === 'NumpadAdd' || event.key === '+' || event.key === '=') {
        event.preventDefault();
        stepScale('in');
      } else if (code === 'Minus' || code === 'NumpadSubtract' || event.key === '-') {
        event.preventDefault();
        stepScale('out');
      } else if (code === 'Digit0' || code === 'Numpad0' || event.key === '0') {
        event.preventDefault();
        stepScale('reset');
      }
    };

    const onKeyUp = (event: KeyboardEvent) => {
      if (!event.ctrlKey && !event.metaKey) armWheel(false);
    };

    const onBlur = () => armWheel(false);

    window.addEventListener('keydown', onZoomCapture, true);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onZoomCapture, true);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', onBlur);
      armWheel(false);
    };
  }, []);

  useEffect(() => {
    return onEvent('lyrics.notice', (payload) => {
      const notice = payload as LyricsNotice | null;
      if (notice?.kind === 'align_star_required') {
        openStar({ intent: 'buy' });
      }
    });
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (hotkeysSuspended()) return;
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
        case 'Space': {
          if (
            event.target instanceof HTMLElement &&
            event.target.closest('[data-ui="window-controls"]')
          ) {
            event.target.blur();
          } else if (event.target instanceof HTMLButtonElement) {
            return;
          }
          event.preventDefault();
          void rpc('player.toggle').catch(() => {});
          break;
        }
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
        case 'Comma':
        case 'Period': {
          const urn = activeSyncedLyricsUrn();
          if (!urn) return;
          event.preventDefault();
          void rpc('lyrics.step_offset', { urn, direction: code === 'Period' ? 1 : -1 }).catch(
            () => {},
          );
          break;
        }
        case 'BracketLeft':
          void rpc('settings.desktop_toggle_sidebar').catch(() => {});
          break;
        case 'Escape':
          void rpc('ui.close_overlay').catch(() => {});
          break;
      }
    };

    const onDockTypeCapture = (event: KeyboardEvent) => {
      if (hotkeysSuspended()) return;
      routeKeyToDock(event);
    };

    const clearWinCtrlFocus = () => {
      const active = document.activeElement;
      if (active instanceof HTMLElement && active.closest('[data-ui="window-controls"]')) {
        active.blur();
      }
    };

    window.addEventListener('keydown', onDockTypeCapture, true);
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('blur', clearWinCtrlFocus);
    window.addEventListener('focus', clearWinCtrlFocus);
    return () => {
      window.removeEventListener('keydown', onDockTypeCapture, true);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('blur', clearWinCtrlFocus);
      window.removeEventListener('focus', clearWinCtrlFocus);
    };
  }, []);

  return null;
});
