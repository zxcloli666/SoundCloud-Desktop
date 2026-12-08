import type { Language, ShellToast } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import { TOAST_KEY_MAP } from './toastKeys';

const pluralCache = new Map<string, Intl.PluralRules>();

function pluralForm(lang: Language, n: number): 'one' | 'few' | 'other' {
  let pr = pluralCache.get(lang);
  if (!pr) {
    pr = new Intl.PluralRules(lang);
    pluralCache.set(lang, pr);
  }
  const cat = pr.select(n);
  if (cat === 'one') return 'one';
  if (cat === 'few') return 'few';
  return 'other';
}

function formatSlowValue(
  seconds: number,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
): string {
  if (seconds >= 60 && seconds % 60 === 0) {
    return t('chPubSlowMinutes', { value: Math.round(seconds / 60) });
  }
  return t('chPubSlowSeconds', { value: seconds });
}

export function toastLabel(
  toast: ShellToast,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
  lang: Language = 'en',
): string {
  const c = toast.counts;
  if (toast.key === 'library.export_done' && c) {
    return t('saveExportDone', { ok: c.ok, total: c.total });
  }
  if (toast.key === 'library.export_done_failed' && c) {
    return t('saveExportDoneFailed', { ok: c.ok, total: c.total, failed: c.failed });
  }
  if (toast.key === 'cache.bulk_done' && c) {
    return t('saveCacheDone', { ok: c.ok, total: c.total });
  }
  if (toast.key === 'cache.bulk_done_failed' && c) {
    return t('saveCacheDoneFailed', { ok: c.ok, total: c.total, failed: c.failed });
  }
  if (toast.key === 'queue.cleared') {
    return t('qCleared', { count: Number(toast.text ?? 0) });
  }
  if (toast.key === 'menu.play_next_done') {
    return t('toastPlayNext', { title: toast.text ?? '' });
  }
  if (toast.key === 'menu.play_last_done') {
    return t('toastPlayLast', { title: toast.text ?? '' });
  }
  if (toast.key === 'selection.queued_next') {
    return t('selQueuedNext', { count: Number(toast.text ?? 0) });
  }
  if (toast.key === 'selection.queued_end') {
    return t('selQueuedEnd', { count: Number(toast.text ?? 0) });
  }
  if (toast.key === 'ui.scale') {
    return t('stUiScaleToast', { value: toast.text ?? '100' });
  }
  if (toast.key === 'audio.device_failed' && toast.text) {
    return `${t('stAudioDeviceFailed')}: ${toast.text}`;
  }
  if (toast.key === 'tray.close_save_failed' && toast.text) {
    return `${t('closePromptSaveFailed')}: ${toast.text}`;
  }
  if (toast.key === 'import.saved') {
    return t('impSaved', { count: Number(toast.text ?? 0) });
  }
  if (toast.key === 'upload.done') {
    return t('upDoneToast', { title: toast.text ?? '' });
  }
  if (toast.key === 'import.paste.spotify') {
    return t('impPasted', { source: t('impSourceSpotify') });
  }
  if (toast.key === 'import.paste.youtube') {
    return t('impPasted', { source: t('impSourceYoutube') });
  }
  if (toast.key === 'import.paste.yandex') {
    return t('impPasted', { source: t('impSourceYandex') });
  }
  if (toast.key === 'chat.share.sent') {
    const count = Number(toast.text ?? 1);
    const form = pluralForm(lang, count);
    const k =
      form === 'one' ? 'chShareSentOne' : form === 'few' ? 'chShareSentFew' : 'chShareSentOther';
    return t(k, { count });
  }
  if (toast.key === 'chat.share.failed') {
    const count = Number(toast.text ?? 1);
    const form = pluralForm(lang, count);
    const k =
      form === 'one'
        ? 'chShareFailedOne'
        : form === 'few'
          ? 'chShareFailedFew'
          : 'chShareFailedOther';
    return t(k, { count });
  }
  if (toast.key === 'chat.public.muted') {
    const [name = '', rawUntil = ''] = (toast.text ?? '').split('\t');
    const until = Number(rawUntil);
    const time =
      Number.isFinite(until) && until > 0
        ? new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit' }).format(until)
        : '';
    return t('chPubToastMuted', { name, time });
  }
  if (toast.key === 'chat.public.unmuted') {
    return t('chPubToastUnmuted', { name: toast.text ?? '' });
  }
  if (toast.key === 'chat.public.banned') {
    return t('chPubToastBanned', { name: toast.text ?? '' });
  }
  if (toast.key === 'chat.public.unbanned') {
    return t('chPubToastUnbanned', { name: toast.text ?? '' });
  }
  if (toast.key === 'chat.public.moderator_on') {
    return t('chPubToastModOn', { name: toast.text ?? '' });
  }
  if (toast.key === 'chat.public.moderator_off') {
    return t('chPubToastModOff', { name: toast.text ?? '' });
  }
  if (toast.key === 'chat.public.slow_on') {
    return t('chPubToastSlow', { value: formatSlowValue(Number(toast.text ?? 0), t) });
  }
  if (toast.key.startsWith('library.export_')) {
    const mapped = TOAST_KEY_MAP[toast.key];
    return mapped ? t(mapped) : t('saveExportFailed');
  }
  if (toast.key === 'themes.mini_player_fallback') {
    const label = t('apThemesMiniPlayerFallbackToast');
    return toast.text ? `${label}: ${toast.text}` : label;
  }
  if (
    toast.key === 'themes.updated' ||
    toast.key === 'themes.revoked' ||
    toast.key === 'themes.download_failed' ||
    toast.key === 'themes.check_failed' ||
    toast.key === 'themes.breaks_ui' ||
    toast.key === 'themes.crash_off'
  ) {
    const mapped = TOAST_KEY_MAP[toast.key];
    if (mapped) return t(mapped, { name: toast.text ?? '' });
  }
  if (toast.text) return toast.text;
  const mapped = TOAST_KEY_MAP[toast.key];
  return mapped ? t(mapped) : t('toastNoticeFallback');
}
