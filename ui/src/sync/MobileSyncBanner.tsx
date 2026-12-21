import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { MobileSyncState } from '../core/gen/rpc';
import { useT } from '../i18n';
import { AlertCircleIcon, Button, CheckIcon, LoaderIcon, SyncIcon } from '../ui';
import './MobileSyncBanner.css';

function sameMobileSync(a: MobileSyncState | null, b: MobileSyncState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.phase === b.phase &&
    a.can_start === b.can_start &&
    a.pending === b.pending &&
    a.synced === b.synced &&
    a.failed === b.failed &&
    a.allow_manual_done === b.allow_manual_done &&
    a.title_key === b.title_key &&
    a.prompt_key === b.prompt_key &&
    a.message_key === b.message_key &&
    a.error === b.error
  );
}

export const MobileSyncBanner = memo(function MobileSyncBanner() {
  const t = useT();
  const state = useSlice('desktop.mobile_sync', (s) => s ?? null, sameMobileSync);

  if (!state || state.phase === 'idle') return null;

  const start = () => void rpc('mobile_sync.start').catch(() => {});
  const done = () => void rpc('mobile_sync.done').catch(() => {});
  const cancel = () => void rpc('mobile_sync.cancel').catch(() => {});
  const dismiss = () => void rpc('mobile_sync.dismiss').catch(() => {});

  const total = Math.max(state.synced + state.pending, state.synced, 1);

  return (
    <div className="msync-wrap" data-ui="mobile-sync-banner" data-phase={state.phase}>
      <div className={`msync-bar is-${state.phase}`}>
        <div className="msync-bar__lead">
          <span className="msync-bar__ico" aria-hidden="true">
            {state.phase === 'done' ? (
              <CheckIcon size={14} />
            ) : state.phase === 'error' ? (
              <AlertCircleIcon size={14} />
            ) : state.phase === 'waiting_user' || state.phase === 'syncing' ? (
              <LoaderIcon size={14} className="msync-bar__spin" />
            ) : (
              <SyncIcon size={14} />
            )}
          </span>
          <div className="msync-bar__copy">
            {state.phase === 'needs_consent' && (
              <>
                <p className="msync-bar__title">{t('syncMobileTitle')}</p>
                <p className="msync-bar__sub">
                  {t('syncMobilePrompt', { count: Math.max(1, state.pending) })}
                </p>
              </>
            )}
            {state.phase === 'waiting_user' && (
              <p className="msync-bar__title">{t('syncMobileWaiting')}</p>
            )}
            {state.phase === 'syncing' && (
              <p className="msync-bar__title">
                {t('syncMobileSyncing', { synced: state.synced, total })}
              </p>
            )}
            {state.phase === 'done' && (
              <p className="msync-bar__title">{t('syncMobileDone', { count: state.synced })}</p>
            )}
            {state.phase === 'error' &&
              (state.error === 'ip_restricted' ? (
                <>
                  <p className="msync-bar__title">SoundCloud временно ограничил синхронизацию</p>
                  <p className="msync-bar__sub">
                    Для вашей сети сработало ограничение. Попробуйте позже или смените сеть/VPN.
                  </p>
                </>
              ) : (
                <p className="msync-bar__title">{t('syncMobileError')}</p>
              ))}
          </div>
        </div>
        <div className="msync-bar__actions">
          {state.phase === 'needs_consent' && (
            <>
              <Button variant="primary" size="xs" pill onClick={start}>
                {t('syncMobileStart')}
              </Button>
              <Button variant="ghost" size="xs" pill onClick={dismiss}>
                {t('syncMobileLater')}
              </Button>
            </>
          )}
          {state.phase === 'waiting_user' && (
            <>
              {state.allow_manual_done && (
                <Button variant="primary" size="xs" pill onClick={done}>
                  {t('syncMobileManualDone')}
                </Button>
              )}
              <Button variant="ghost" size="xs" pill onClick={cancel}>
                {t('syncMobileCancel')}
              </Button>
            </>
          )}
          {state.phase === 'syncing' && (
            <Button variant="ghost" size="xs" pill onClick={cancel}>
              {t('syncMobileCancel')}
            </Button>
          )}
          {state.phase === 'done' && (
            <Button variant="ghost" size="xs" pill onClick={dismiss}>
              {t('syncMobileClose')}
            </Button>
          )}
          {state.phase === 'error' && (
            <>
              {state.error !== 'ip_restricted' && (
                <Button variant="primary" size="xs" pill onClick={start}>
                  {t('syncMobileStart')}
                </Button>
              )}
              <Button variant="ghost" size="xs" pill onClick={dismiss}>
                {t('syncMobileClose')}
              </Button>
            </>
          )}
        </div>
      </div>
    </div>
  );
});
