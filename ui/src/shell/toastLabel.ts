import type { Language, ShellToast } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';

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

const TOAST_KEY_MAP: Record<string, MessageKey> = {
  'themes.safe_mode_off': 'toastSafeModeOff',
  'themes.safe_mode_on': 'toastSafeModeOn',
  'themes.safe_mode_relaunch': 'apThemesSafeRelaunch',
  'themes.updated': 'apThemesUpdatedToast',
  'themes.revoked': 'apThemesRevokedToast',
  'themes.download_failed': 'apThemesDownloadFailed',
  'themes.check_failed': 'apThemesCheckFailed',
  'themes.breaks_ui': 'apThemesBreaksUi',
  'themes.crash_off': 'apThemesCrashOff',
  'themes.font_upload_failed': 'apFontUploadFailed',
  'wallpaper.added': 'apWpAdded',
  'wallpaper.load_error': 'apWpLoadError',
  'wallpaper.pick_error': 'apWpPickError',
  'render_mode.failed': 'apSoftRenderFailed',
  'people.follow_failed': 'toastPeopleFollowFailed',
  'people.blocked': 'toastPeopleBlocked',
  'people.unblocked': 'toastPeopleUnblocked',
  'people.block_failed': 'toastPeopleBlockFailed',
  'people.pinned': 'toastPeoplePinned',
  'people.unpinned': 'toastPeopleUnpinned',
  'people.signed_out': 'toastPeopleSignedOut',
  'people.aura_failed': 'toastPeopleAuraFailed',
  'link.phone_completed': 'mlPhaseCompleted',
  'link.phone_mismatch': 'mlPhaseMismatch',
  'link.phone_failed': 'mlPhaseFailed',
  'link.phone_expired': 'mlPhaseExpired',
  'import.bad_file': 'impErrBadFile',
  'upload.cancelled': 'upCancelled',
  'upload.failed': 'upFailedToast',
  'cache.bulk_cancelled': 'saveCacheCancelled',
  'cache.bulk_empty': 'saveEmpty',
  'cache.bulk_busy': 'saveBulkBusy',
  'cache.bulk_busy_likes': 'saveBulkBusyLikes',
  'cache.bulk_busy_playlist': 'saveBulkBusyPlaylist',
  'cache.bulk_busy_album': 'saveBulkBusyAlbum',
  'library.export_cancelled': 'saveExportCancelled',
  'library.export_failed': 'saveExportFailed',
  'menu.downloaded': 'toastDownloaded',
  'menu.link_copied': 'toastLinkCopied',
  'menu.label_copied': 'toastLabelCopied',
  'menu.copy_failed': 'toastCopyFailed',
  'pay.notice.bind_removed_card': 'spBindRemovedCard',
  'pay.notice.bind_removed_sbp': 'spBindSbpRemoved',
  'pay.notice.bind_remove_failed': 'spBindRemoveError',
  'pay.notice.subscription_canceled': 'spManageCanceled',
  'pay.notice.subscription_cancel_failed': 'spManageCancelError',
  'pay.notice.trial_canceled': 'spTrialCanceled',
  'pay.notice.trial_cancel_failed': 'spTrialCancelError',
  'pay.notice.seat_removed': 'spSharedSeatRemoved',
  'pay.notice.invite_regenerated': 'spSharedInviteRegenerated',
  'pay.notice.left_shared': 'spSharedMemberLeft',
  'pay.notice.shared_failed.invite_invalid': 'spErrInviteInvalid',
  'pay.notice.shared_failed.plan_full': 'spErrPlanFull',
  'pay.notice.shared_failed.plan_expired': 'spErrPlanExpired',
  'pay.notice.shared_failed.own_plan': 'spErrOwnPlan',
  'pay.notice.shared_failed.owner_of_plan': 'spErrOwnerOfPlan',
  'pay.notice.shared_failed.already_member': 'spErrAlreadyMember',
  'pay.notice.shared_failed.in_other_plan': 'spErrInOtherPlan',
  'pay.notice.shared_failed.member_of_plan': 'spErrMemberOfPlan',
  'pay.notice.shared_failed.too_many_members': 'spErrTooManyMembers',
  'pay.notice.shared_failed.removal_limit': 'spErrRemovalLimit',
  'pay.notice.shared_failed.not_a_member': 'spErrNotAMember',
  'pay.notice.shared_failed.generic': 'spErrGeneric',
  'pay.notice.checkout_failed.declined': 'spOrderReasonDeclined',
  'pay.notice.checkout_failed.relink': 'spOrderReasonRelink',
  'pay.notice.checkout_failed.aborted': 'spOrderReasonAborted',
  'pay.notice.checkout_failed.expired': 'spOrderReasonExpired',
  'pay.notice.checkout_failed.confirm_closed': 'spOrderReasonConfirmClosed',
  'pay.notice.checkout_failed.bind_needed': 'spErrBindNeeded',
  'pay.notice.checkout_failed.charge_in_progress': 'spErrChargeInProgress',
  'pay.notice.checkout_failed.method_unavailable': 'spErrMethodUnavailable',
  'pay.notice.checkout_failed.member_of_plan': 'spErrMemberOfPlan',
  'pay.notice.checkout_failed.too_many_members': 'spErrTooManyMembers',
  'pay.notice.checkout_failed.offer_needs_bind': 'spErrOfferNeedsBind',
  'pay.notice.checkout_failed.offer_used': 'spErrOfferUsed',
  'pay.notice.checkout_failed.offer_device_used': 'spErrOfferDeviceUsed',
  'pay.notice.checkout_failed.offer_card_used': 'spErrOfferCardUsed',
  'pay.notice.checkout_failed.generic': 'spCheckoutError',
  'notice.perf.perfAutoLight': 'perfAutoLightToast',
  'notice.perf.softwareRenderingAutoLight': 'perfSoftRenderAutoLightToast',
  'autostart.denied': 'stAutostartDenied',
  'autostart.failed': 'stAutostartFailed',
  'audio.device_switched': 'stAudioDeviceSwitched',
  'audio.device_failed': 'stAudioDeviceFailed',
  'cache.cleared': 'stCacheCleared',
  'cache.clear_failed': 'stCacheClearFailed',
  'cache.likes_empty': 'stCacheLikesEmpty',
  'cache.likes_failed': 'offBulkBusy',
  'storage.forget_failed': 'stStorageErrFailed',
  'hotkeys.saved': 'hkSavedToast',
  'hotkeys.save_failed': 'hkSaveFailedToast',
  'scrobble.connected': 'stScrobbleConnected',
  'scrobble.refresh_failed': 'stScrobbleNetworkError',
  'scrobble.connect_failed': 'stScrobbleNetworkError',
  'diag.report_sent': 'stHelpReportSent',
  'diag.report_failed': 'stHelpReportFailed',
  'css.asset_added': 'stCssAssetAdded',
  'css.asset_failed': 'stCssAssetFailed',
  'updater.up_to_date': 'stUpdatesUpToDate',
  'updater.failed': 'stUpdatesFailed',
  'tray.close_save_failed': 'closePromptSaveFailed',
  'lyrics.save_refused': 'lySaveRefused',
  'lyrics.reset_failed': 'lyResetFailed',
  'chat.news_act_failed': 'chErrGeneric',
  'chat.error.unavailable': 'chErrUnavailable',
  'chat.error.request_limit': 'chErrRequestLimit',
  'chat.error.too_young': 'chErrTooYoung',
  'chat.error.send_limited': 'chErrSendLimited',
  'chat.error.slow_mode': 'chErrSlowMode',
  'chat.error.busy': 'chErrBusy',
  'chat.error.offline': 'chErrOffline',
  'chat.error.disabled': 'chErrDisabled',
  'chat.error.send_paused': 'chErrSendPaused',
  'chat.error.muted': 'chErrMuted',
  'chat.error.not_member': 'chErrNotMember',
  'chat.error.generic': 'chErrGeneric',
  'voice.failed.model_download': 'vsErrModelDownload',
  'voice.failed.model_delete': 'vsErrModelDelete',
  'voice.failed.model_cancel': 'vsErrModelCancel',
  'voice.failed.mic_access': 'vsErrMicAccess',
  'voice.failed.notes_add': 'vsErrNotesAdd',
  'voice.failed.notes_forget': 'vsErrNotesForget',
  'voice.failed.history_clear': 'vsErrHistoryClear',
  'voice.failed.undo': 'vsErrUndo',
  'voice.failed.preview': 'vsErrPreview',
  'voice.failed.devices_rescan': 'vsErrDevicesRescan',
  'voice.failed.hotkey': 'vsErrHotkey',
  'voice.failed.patch': 'vsErrPatch',
  'chat.embeds.no_tracks': 'chEmbUserNoTracks',
  'chat.public.slow_off': 'chPubToastSlowOff',
  'chat.invite.copied': 'chMsgInviteCopied',
  'chat.invite.copy_failed': 'chMsgCopyFailed',
  'chat.drop.outside_thread': 'chMedDropElsewhere',
  'chat.drop.not_audio': 'chMedDropNotAudio',
  'chat.media.pick_failed': 'chMedErrGeneric',
  'chat.media.avatar_failed': 'chMedAvFailed',
  'chat.media.error.media_star_required': 'chMedErrMediaStarRequired',
  'chat.media.error.media_uploads_paused': 'chMedErrMediaUploadsPaused',
  'chat.media.error.room_star_required': 'chMedErrRoomStarRequired',
  'chat.media.error.quota_exceeded': 'chMedErrQuotaExceeded',
  'chat.media.error.too_large': 'chMedErrInvalid',
  'chat.media.error.unsupported_media': 'chMedErrInvalid',
  'chat.media.error.invalid': 'chMedErrInvalid',
  'chat.media.error.offline': 'chMedErrOffline',
  'chat.media.error.busy': 'chMedErrBusy',
  'chat.media.error.slow_mode': 'chMedErrSlowMode',
  'chat.media.error.send_limited': 'chMedErrSendLimited',
  'chat.media.error.request_limit': 'chMedErrRequestLimit',
  'chat.media.error.read_limited': 'chMedErrReadLimited',
  'chat.media.error.not_member': 'chMedErrNotMember',
  'chat.media.error.unavailable': 'chMedErrUnavailable',
  'chat.media.error.disabled': 'chMedErrDisabled',
  'chat.media.error.not_ready': 'chMedErrNotReady',
  'chat.media.error.crypto': 'chMedErrCrypto',
  'chat.media.error.store': 'chMedErrStore',
  'chat.media.error.media_missing': 'chMedErrMediaMissing',
  'chat.media.error.send_paused': 'chMedErrSendPaused',
  'chat.media.error.muted': 'chMedErrMuted',
  'chat.media.error.backdrop_cooldown': 'chMedErrBackdropCooldown',
  'chat.media.error.generic': 'chMedErrGeneric',
};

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
