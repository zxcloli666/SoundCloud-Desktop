import { memo } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useCapabilities, useSlice } from '../core';
import type { Language, ShellToast } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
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
import { toastLabel } from './toastLabel';
import './ToastHost.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const ExportEndToastCard = memo(function ExportEndToastCard({
  toast,
  lang,
}: {
  toast: ShellToast;
  lang: Language;
}) {
  const t = useT();
  const caps = useCapabilities();
  const success = toast.key === 'library.export_done';
  const skipped = toast.counts?.skipped ?? 0;

  return (
    <div data-ui="toast" data-sonner-toast="" data-tone={toast.tone} className="sh-export-toast">
      <div className="sh-export-toast__top">
        <span className={success ? 'sh-export-toast__ic is-ok' : 'sh-export-toast__ic'}>
          {success ? <CheckIcon size={16} /> : <FolderInputIcon size={16} />}
        </span>
        <div className="sh-export-toast__body">
          <div className="sh-export-toast__head">{toastLabel(toast, t, lang)}</div>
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
      {caps.file_reveal && toast.action_key === 'export_reveal' && (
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
            <span className="sh-toast__msg">{toastLabel(toast, t, lang)}</span>
            {toast.action_key === 'undo_queue_clear' ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                data-ui="toast-undo"
                onClick={() => {
                  void rpc('player.queue_undo_clear').catch(() => {});
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {t('qUndo')}
              </Button>
            ) : toast.import_link ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  if (toast.import_link) {
                    void rpc('import.open_dialog', { tab: 'link', value: toast.import_link }).catch(
                      () => {},
                    );
                  }
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {t('impStart')}
              </Button>
            ) : toast.undo_playlist ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                data-ui="toast-undo"
                onClick={() => {
                  if (toast.undo_playlist) {
                    void rpc('ui.playlist_undo_order', { urn: toast.undo_playlist }).catch(
                      () => {},
                    );
                  }
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {toast.action_label || t('plUndo')}
              </Button>
            ) : toast.undo_comment ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  if (toast.undo_comment) {
                    void rpc('library.comment_undo_delete', { comment: toast.undo_comment }).catch(
                      () => {},
                    );
                  }
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {toast.action_label || t('trUndo')}
              </Button>
            ) : toast.action_key === 'perf_undo' ? (
              <Button
                variant="ghost"
                size="xs"
                pill
                onClick={() => {
                  void rpc('settings.desktop_set_perf_mode', { mode: 'beauty' }).catch(() => {});
                  void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                }}
              >
                {t('perfAutoLightUndo')}
              </Button>
            ) : toast.action_key === 'phone_link' ? (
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
              toast.action_route &&
              toast.action_key && (
                <Button
                  variant="ghost"
                  size="xs"
                  pill
                  onClick={() => {
                    if (toast.action_route) navigate(toast.action_route);
                    void rpc('ui.dismiss_toast', { id: toast.id }).catch(() => {});
                  }}
                >
                  {toast.action_key === 'settings'
                    ? t('navSettings')
                    : toast.action_key === 'open_playlist'
                      ? t('impOpenPlaylist')
                      : toast.action_key === 'releases_open'
                        ? toast.action_label || t('releasesOpen')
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
