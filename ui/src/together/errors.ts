import type { RoomError } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

export const CODE_LENGTH = 6;
const CODE_ALPHABET = /[^ABCDEFGHJKLMNPQRSTUVWXYZ23456789]/g;

export function cleanCode(input: string): string {
  return input.toUpperCase().replace(CODE_ALPHABET, '').slice(0, CODE_LENGTH);
}

export function roomErrorKey(error: RoomError | null | undefined, openRoom = false): MessageKey {
  switch (error) {
    case 'not_found':
      return openRoom ? 'tgErrClosed' : 'tgErrNotFound';
    case 'closed':
      return 'tgErrClosed';
    case 'full':
      return 'tgErrFull';
    case 'sign_in':
      return 'tgErrSignIn';
    case 'banned':
      return 'tgErrBanned';
    case 'offline':
      return 'tgErrOffline';
    case 'star_required':
    case 'media_star_required':
    case 'backdrop_star_required':
      return 'tgErrStarRequired';
    case 'request_limit':
    case 'backdrop_cooldown':
      return 'tgErrRequestLimit';
    default:
      return 'tgErrGeneric';
  }
}
