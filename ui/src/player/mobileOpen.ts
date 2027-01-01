export const OPEN_MOBILE_PLAYER_EVENT = 'scd:open-mobile-player';

export function requestOpenMobilePlayer() {
  if (typeof window === 'undefined') return;
  window.dispatchEvent(new Event(OPEN_MOBILE_PLAYER_EVENT));
}
