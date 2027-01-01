import { useCallback, useEffect, useSyncExternalStore } from 'react';
import { isAndroidPlatform, onEvent, rpc, useCapabilities, useSlice } from '../core';
import type { ChatOpened } from '../core/gen/rpc';
import { navigate, usePathname } from '../router';
import { openSettings } from '../settings/openSettings';

export const DOCK_LIST = 'list';
export const DOCK_ROOM = 'room';
export const NEWS_ID = 'news';
export const DOCK_MIN = 320;
export const DOCK_MAX = 480;
export const DOCK_DEFAULT = 360;
const DOCK_OVERLAY_BELOW = 1040;
const CHATS_PATH = /^\/chats(\/|$)/;

let outsidePath = '/home';

export function chatPath(convId: string): string {
  return `/chats/${encodeURIComponent(convId)}`;
}

export function lastOutsidePath(): string {
  return outsidePath;
}

export function isChatsPath(pathname: string): boolean {
  return CHATS_PATH.test(pathname);
}

export function useOnChatsPage(): boolean {
  return isChatsPath(usePathname());
}

export function useRememberOutsidePath(): void {
  const pathname = usePathname();
  useEffect(() => {
    if (!CHATS_PATH.test(pathname)) outsidePath = pathname;
  }, [pathname]);
}

function subscribeResize(onChange: () => void): () => void {
  window.addEventListener('resize', onChange);
  return () => window.removeEventListener('resize', onChange);
}

function readViewportWidth(): number {
  return typeof window === 'undefined' ? 1280 : window.innerWidth;
}

export function useViewportWidth(): number {
  return useSyncExternalStore(subscribeResize, readViewportWidth, () => 1280);
}

export type DockMode = 'hidden' | 'docked' | 'overlay';

export function useDockMode(): DockMode {
  const shown = useSlice('ui.chat_shell', (s) => s?.shown ?? false);
  const open = useSlice('ui.chat_dock', (d) => d?.dock_open ?? false);
  const onPage = useOnChatsPage();
  const wide = useViewportWidth() >= DOCK_OVERLAY_BELOW;
  if (!shown || !open || onPage) return 'hidden';
  return wide ? 'docked' : 'overlay';
}

export function useChatDockWidth(): number {
  const mode = useDockMode();
  const width = useSlice('ui.chat_dock', (d) => d?.dock_width ?? DOCK_DEFAULT);
  return mode === 'docked' ? width : 0;
}

export function openChatInContext(convId: string, onPage: boolean): void {
  if (convId === NEWS_ID) {
    navigate(chatPath(NEWS_ID));
    return;
  }
  if (onPage || isAndroidPlatform()) {
    navigate(chatPath(convId));
  } else {
    void rpc('chat.dock_show', { view: convId }).catch(() => {});
  }
}

export function useOpenChat(): (convId: string) => void {
  const onPage = useOnChatsPage();
  return useCallback((convId: string) => openChatInContext(convId, onPage), [onPage]);
}

export function useOpenRoomChat(): () => void {
  const onPage = useOnChatsPage();
  return useCallback(() => {
    if (onPage || isAndroidPlatform()) {
      navigate(chatPath(DOCK_ROOM));
    } else {
      void rpc('chat.dock_show', { view: DOCK_ROOM }).catch(() => {});
    }
  }, [onPage]);
}

export function useMoveToDock(): (convId: string) => void {
  const onPage = useOnChatsPage();
  return useCallback(
    (convId: string) => {
      if (isAndroidPlatform()) {
        navigate(chatPath(convId));
        return;
      }
      void rpc('chat.dock_show', { view: convId }).catch(() => {});
      if (onPage) navigate(lastOutsidePath());
    },
    [onPage],
  );
}

function isEditable(el: EventTarget | null): boolean {
  return (
    el instanceof HTMLInputElement ||
    el instanceof HTMLTextAreaElement ||
    (el instanceof HTMLElement && el.isContentEditable)
  );
}

function matchesDockHotkey(event: KeyboardEvent, hotkey: string): boolean {
  const parts = hotkey.split('+').filter(Boolean);
  if (parts.length === 0) return false;
  const keyCode = parts[parts.length - 1];
  if (event.code !== keyCode) return false;
  const mods = new Set(parts.slice(0, -1));
  return (
    event.ctrlKey === mods.has('Control') &&
    event.altKey === mods.has('Alt') &&
    event.shiftKey === mods.has('Shift') &&
    event.metaKey === mods.has('Super')
  );
}

export function useDockHotkey(): void {
  const caps = useCapabilities();
  const hotkey = useSlice('ui.chat_dock', (d) => d?.hotkey ?? '');
  useEffect(() => {
    if (!hotkey || !caps.hotkeys) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.repeat) return;
      if (!matchesDockHotkey(event, hotkey)) return;
      const strong = event.ctrlKey || event.metaKey;
      if (isEditable(event.target) && !strong) return;
      event.preventDefault();
      void rpc('ui.chat_dock_toggle').catch(() => {});
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [hotkey, caps.hotkeys]);
}

export function useNotifyOpen(): void {
  const openChat = useOpenChat();
  useEffect(() => {
    const handle = (payload: unknown) => {
      const opened = payload as ChatOpened | null;
      if (opened?.conv) {
        openChat(opened.conv);
      } else if (isAndroidPlatform()) {
        openSettings('chats');
      } else {
        navigate('/chats');
      }
    };
    const offChat = onEvent('chat.open', handle);
    const offUi = onEvent('ui.chat_open', handle);
    return () => {
      offChat();
      offUi();
    };
  }, [openChat]);
}

export function clampDockWidth(width: number): number {
  return Math.round(Math.max(DOCK_MIN, Math.min(DOCK_MAX, width)));
}
