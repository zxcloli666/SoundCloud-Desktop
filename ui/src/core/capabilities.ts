import type { Capabilities } from './gen/rpc';
import * as store from './store';
import { useSlice } from './useSlice';

export const DEFAULT_CAPABILITIES: Capabilities = {
  tray: true,
  miniplayer: true,
  hotkeys: true,
  wallpaper: true,
  discord: true,
  obs: true,
  updater: true,
  autostart: true,
  app_icon: true,
  desktop_layout: true,
  notifications: true,
  app_badge: true,
  call_proxy: true,
  voice: true,
  recognize: true,
  lyrics_align: true,
  file_reveal: true,
  mobile_sync: true,
  chats: true,
  rooms: true,
  payments: true,
};

export function getCapabilities(): Capabilities {
  return (store.get('app.capabilities') as Capabilities | undefined) ?? DEFAULT_CAPABILITIES;
}

export function useCapabilities(): Capabilities {
  return useSlice('app.capabilities', (caps) => caps ?? DEFAULT_CAPABILITIES);
}
