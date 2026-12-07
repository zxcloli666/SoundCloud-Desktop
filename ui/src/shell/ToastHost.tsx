import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { Language, ShellToast } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { navigate } from '../router';
import {
  Button,
  CheckIcon,
  CloseIcon,
  FolderInputIcon,
  FolderOpenIcon,
  formatExportSkipped,
  IconButton,
} from '../ui';
import './ToastHost.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const TOAST_KEY_MAP: Record<string, MessageKey> = {
  'themes.safe_mode_off': 'toastSafeModeOff',
  'themes.safe_mode_on': 'toastSafeModeOn',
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
};

function toastLabel(
  toast: ShellToast,
  t: (key: MessageKey, vars?: Record<string, string | number>) => string,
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
  if (toast.key.startsWith('library.export_')) {
    const mapped = TOAST_KEY_MAP[toast.key];
    return mapped ? t(mapped) : t('saveExportFailed');
  }
  if (toast.text) return toast.text;
  const mapped = TOAST_KEY_MAP[toast.key];
  return mapped ? t(mapped) : t('toastNoticeFallback');
}

const ExportEndToastCard = memo(function ExportEndToastCard({
  toast,
  lang,
}: {
  toast: ShellToast;
  lang: Language;
}) {
  const t = useT();
  const success = toast.key === 'library.export_done';
  const skipped = toast.counts?.skipped ?? 0;

  return (
    <div data-ui="toast" data-sonner-toast="" data-tone={toast.tone} className="sh-export-toast">
      <div className="sh-export-toast__top">
        <span className={success ? 'sh-export-toast__ic is-ok' : 'sh-export-toast__ic'}>
          {success ? <CheckIcon size={16} /> : <FolderInputIcon size={16} />}
        </span>
        <div className="sh-export-toast__body">
          <div className="sh-export-toast__head">{toastLabel(toast, t)}</div>
          {(toast.text || toast.badge) && (
            <div className="sh-export-toast__meta">
              {toast.text && <span className="sh-export-toast__title">{toast.text}</span>}
              {toast.badge && <span className="sh-export-toast__fmt">{toast.badge}</span>}
            </div>
          )}
          {skipped > 0 && (
            <div className="sh-export-toast__skip">{formatExportSkipped(t, lang, skipped)}</div>
          )}
        </div>
        <IconButton
          variant="ghost"
          size="xs"
          aria-label={t('close')}
          icon={<CloseIcon size={11} />}
          onClick={() => void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {})}
        />
      </div>
      {toast.actionKey === 'export_reveal' && (
        <div className="sh-export-toast__foot">
          <button
            type="button"
            className="sh-export-toast__reveal"
            onClick={() => void rpc('library.export_reveal').catch(() => {})}
          >
            <FolderOpenIcon size={13} />
            <span>{t('saveShowInFolder')}</span>
          </button>
        </div>
      )}
    </div>
  );
});

export const ToastHost = memo(function ToastHost() {
  const t = useT();
  const lang = useLang();
  const toasts = useSlice('ui.toasts', (list) => list ?? []);
  if (toasts.length === 0) return null;

  return createPortal(
    <div className="sh-toasts" aria-live="polite">
      {toasts.map((toast) =>
        toast.key.startsWith('library.export_') ? (
          <ExportEndToastCard key={toast.id} toast={toast} lang={lang} />
        ) : (
          <div
            key={toast.id}
            data-ui="toast"
            data-sonner-toast=""
            data-tone={toast.tone}
            className="sh-toast"
          >
            <span className="sh-toast__dot" aria-hidden="true" />
            <span className="sh-toast__msg">{toastLabel(toast, t)}</span>
            {toast.importLink ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  if (toast.importLink) {
                    void rpc('import.open_dialog', { tab: 'link', value: toast.importLink }).catch(
                      () => {},
                    );
                  }
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {t('impStart')}
              </Button>
            ) : toast.undoComment ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  if (toast.undoComment) {
                    void rpc('library.comment_undo_delete', { comment: toast.undoComment }).catch(
                      () => {},
                    );
                  }
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {toast.actionLabel || t('trUndo')}
              </Button>
            ) : toast.actionKey === 'phone_link' ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  void rpc('link.phone_open').catch(() => {});
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {t('mlRetry')}
              </Button>
            ) : (
              toast.actionRoute &&
              toast.actionKey && (
                <Button
                  variant="ghost"
                  size="xs"
                  pill
                  onClick={() => {
                    if (toast.actionRoute) navigate(toast.actionRoute);
                    void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                  }}
                >
                  {toast.actionKey === 'settings'
                    ? t('navSettings')
                    : toast.actionKey === 'open_playlist'
                      ? t('impOpenPlaylist')
                      : t('open')}
                </Button>
              )
            )}
            <IconButton
              variant="ghost"
              size="xs"
              aria-label={t('close')}
              icon={<CloseIcon size={10} />}
              onClick={() => void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {})}
            />
          </div>
        ),
      )}
    </div>,
    portalRoot(),
  );
});
