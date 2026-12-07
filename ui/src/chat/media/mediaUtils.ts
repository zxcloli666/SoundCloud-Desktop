import { type CSSProperties, type SyntheticEvent, useEffect, useState } from 'react';
import { useSlice } from '../../core';
import type { ChatAlbumBox, ChatAlbumTile, ChatError } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export function useCalmMotion(): boolean {
  const light = useSlice('ui.perf', (p) => p?.light ?? false);
  const [reduced, setReduced] = useState(() =>
    typeof window !== 'undefined' && window.matchMedia
      ? window.matchMedia('(prefers-reduced-motion: reduce)').matches
      : false,
  );

  useEffect(() => {
    if (typeof window === 'undefined' || !window.matchMedia) return;
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    const onChange = () => setReduced(mq.matches);
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  }, []);

  return light || reduced;
}

export function hideOnError(event: SyntheticEvent<HTMLImageElement>): void {
  event.currentTarget.style.visibility = 'hidden';
}

export function tileStyle(box: ChatAlbumBox, tile: ChatAlbumTile): CSSProperties {
  const w = Math.max(1, box.width);
  const h = Math.max(1, box.height);
  return {
    left: `${(tile.left / w) * 100}%`,
    top: `${(tile.top / h) * 100}%`,
    width: `${(tile.width / w) * 100}%`,
    height: `${(tile.height / h) * 100}%`,
  };
}

export function uploadErrorKey(error: ChatError | null | undefined): MessageKey {
  if (!error) return 'chMedErrGeneric';
  switch (error.code) {
    case 'quota_exceeded':
      return 'chMedErrQuotaExceeded';
    case 'media_star_required':
      return 'chMedErrMediaStarRequired';
    case 'room_star_required':
      return 'chMedErrRoomStarRequired';
    case 'media_uploads_paused':
      return 'chMedErrMediaUploadsPaused';
    case 'media_missing':
      return 'chMedErrMediaMissing';
    case 'send_limited':
      return 'chMedErrSendLimited';
    case 'not_member':
      return 'chMedErrNotMember';
    case 'unavailable':
      return 'chMedErrUnavailable';
    case 'invalid':
      return 'chMedErrInvalid';
    case 'offline':
      return 'chMedErrOffline';
    case 'busy':
      return 'chMedErrBusy';
    case 'not_ready':
      return 'chMedErrNotReady';
    case 'crypto':
      return 'chMedErrCrypto';
    case 'store':
      return 'chMedErrStore';
    case 'request_limit':
      return 'chMedErrRequestLimit';
    case 'read_limited':
      return 'chMedErrReadLimited';
    case 'disabled':
      return 'chMedErrDisabled';
    case 'backdrop_cooldown':
      return 'chMedErrBackdropCooldown';
    case 'send_paused':
      return 'chMedErrSendPaused';
    case 'muted':
      return 'chMedErrMuted';
    case 'slow_mode':
      return 'chMedErrSlowMode';
    case 'epoch_stale':
    case 'device_cap':
    case 'clock':
    case 'pow_required':
    case 'replay':
    case 'device_revoked':
    case 'relogin_required':
    case 'session_bound_other':
    case 'too_young':
    case 'backdrop_star_required':
    case 'not_found':
    case 'internal':
    case 'keychain':
    case 'keychain_denied':
    case 'protocol':
      return 'chMedErrGeneric';
  }
}
