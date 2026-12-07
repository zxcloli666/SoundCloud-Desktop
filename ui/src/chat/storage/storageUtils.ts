import type { ChatStorageErrorCode } from '../../core/gen/rpc';
import type { MessageKey } from '../../i18n';

export function storageErrorKey(code: ChatStorageErrorCode): MessageKey {
  switch (code) {
    case 'read_limited':
      return 'chStoErrReadLimited';
    case 'request_limit':
      return 'chStoErrRequestLimit';
    case 'offline':
      return 'chStoErrOffline';
    case 'invalid':
      return 'chStoErrInvalid';
    case 'quota_exceeded':
      return 'chStoErrQuotaExceeded';
    case 'generic':
      return 'chStoErrGeneric';
  }
}

export function shallowEq<T extends Record<string, unknown> | null>(a: T, b: T): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  const keys = Object.keys(a);
  if (keys.length !== Object.keys(b).length) return false;
  for (const key of keys) {
    if (!Object.is(a[key], b[key])) return false;
  }
  return true;
}
