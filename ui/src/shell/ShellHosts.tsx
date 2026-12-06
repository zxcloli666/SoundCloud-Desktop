import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import type { ShellToast } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { Button, CloseIcon, IconButton, Modal } from '../ui';
import './ShellHosts.css';

export { QueueDrawer } from './QueueDrawer';

const IS_MAC = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const ThemeTryBar = memo(function ThemeTryBar() {
  const t = useT();
  const trial = useSlice('themes.trial', (s) => s?.active ?? null);
  if (!trial) return null;

  return createPortal(
    <div className="sh-try-wrap">
      <div className="sh-try-bar">
        <span className="sh-try-bar__time">{trial.remainingSecs}s</span>
        <span className="sh-try-bar__name">{trial.name}</span>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => void rpc('themes.try_revert').catch(() => {})}
        >
          {t('themeRevert')}
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={() => void rpc('themes.try_keep').catch(() => {})}
        >
          {t('themeKeep')}
        </Button>
      </div>
    </div>,
    portalRoot(),
  );
});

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
  if (toast.text) return toast.text;
  const mapped = TOAST_KEY_MAP[toast.key];
  return mapped ? t(mapped) : t('toastNoticeFallback');
}

export const ToastHost = memo(function ToastHost() {
  const t = useT();
  const toasts = useSlice('ui.toasts', (list) => list ?? []);
  if (toasts.length === 0) return null;

  return createPortal(
    <div className="sh-toasts" aria-live="polite">
      {toasts.map((toast) => (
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
      ))}
    </div>,
    portalRoot(),
  );
});

const SHORTCUTS: ReadonlyArray<{
  group: MessageKey;
  rows: ReadonlyArray<{ label: MessageKey; keys: string[] }>;
}> = [
  {
    group: 'kbGroupPlayback',
    rows: [
      { label: 'kbPlayPause', keys: ['Space', 'K'] },
      { label: 'kbSeekBack', keys: ['←'] },
      { label: 'kbSeekForward', keys: ['→'] },
      { label: 'kbPrevTrack', keys: ['P'] },
      { label: 'kbNextTrack', keys: ['N'] },
      { label: 'kbShuffle', keys: ['S'] },
      { label: 'kbRepeat', keys: ['R'] },
      { label: 'kbAbLoop', keys: ['B'] },
      { label: 'kbVolumeUp', keys: ['↑'] },
      { label: 'kbVolumeDown', keys: ['↓'] },
      { label: 'kbMute', keys: ['M'] },
    ],
  },
  {
    group: 'kbGroupNavigation',
    rows: [{ label: 'kbSearch', keys: [IS_MAC ? '⌘' : 'Ctrl', 'K'] }],
  },
  {
    group: 'kbGroupPanels',
    rows: [
      { label: 'kbQueue', keys: ['Q'] },
      { label: 'kbLyrics', keys: ['L'] },
      { label: 'kbSidebar', keys: ['['] },
      { label: 'kbFullscreen', keys: ['F11'] },
      { label: 'kbSafeCss', keys: [IS_MAC ? '⌘' : 'Ctrl', IS_MAC ? '⌥' : 'Alt', 'Shift', 'C'] },
      { label: 'kbShortcuts', keys: [IS_MAC ? '⌘' : 'Ctrl', '/'] },
    ],
  },
];

export const KeybindingsModal = memo(function KeybindingsModal() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.shortcutsOpen ?? false);
  const close = () => void rpc('ui.set_shortcuts_open', { open: false }).catch(() => {});

  return (
    <Modal
      open={open}
      title={t('kbTitle')}
      subtitle={t('kbHint')}
      closeLabel={t('close')}
      onClose={close}
      footer={
        <Button variant="ghost" size="md" onClick={close}>
          {t('close')}
        </Button>
      }
    >
      <div className="sh-kb-groups">
        {SHORTCUTS.map((group) => (
          <div key={group.group} className="sh-kb-group">
            <h3 className="sh-kb-group__title">{t(group.group)}</h3>
            {group.rows.map((row) => (
              <div key={row.label} className="sh-kb-row">
                <span className="sh-kb-row__label">{t(row.label)}</span>
                <span className="sh-kb-row__keys">
                  {row.keys.map((key) => (
                    <kbd key={key} data-ui="kbd" className="sh-kb-cap">
                      {key}
                    </kbd>
                  ))}
                </span>
              </div>
            ))}
          </div>
        ))}
      </div>
    </Modal>
  );
});
