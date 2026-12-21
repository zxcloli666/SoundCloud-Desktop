import type { LoginError } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

type Translator = (key: MessageKey, vars?: Record<string, string | number>) => string;

export function oauthErrorText(error: LoginError, t: Translator): { title: string; desc: string } {
  switch (error.kind) {
    case 'unreachable':
      return { title: t('auErrServerTitle'), desc: t('auErrServerDesc') };
    case 'limited':
      return {
        title: t('auErrLimitedTitle'),
        desc: t('auErrLimitedDesc', { seconds: error.retry_after_s ?? 60 }),
      };
    case 'expired':
      return {
        title: t('auErrExpiredTitle'),
        desc: error.message || t('auErrExpiredDesc'),
      };
    default:
      return {
        title: t('auErrFailedTitle'),
        desc: error.message || t('auErrFailedDesc'),
      };
  }
}
