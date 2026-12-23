import { memo, type ReactNode, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LibrarySyncNotice } from '../core/gen/rpc';
import { useVisibleInterval } from '../core/visibility';
import { useT } from '../i18n';
import { navigate } from '../router';
import { syncTimeText } from '../sync';
import { HelpLink, SyncWait, type WaitScope, WaitStrip } from '../sync-wait';
import { Button, Empty, LoaderIcon, LockIcon, RotateCcwIcon, Skeleton, WifiOffIcon } from '../ui';
import './LibraryNotices.css';

const WAIT_TICK_MS = 60_000;

export const SyncNoticeCard = memo(function SyncNoticeCard({
  notice,
  ownedByMe = true,
  scope = 'tracks',
  onRetry,
}: {
  notice: LibrarySyncNotice;
  ownedByMe?: boolean;
  scope?: WaitScope;
  onRetry?: () => void;
}) {
  const t = useT();
  const premium = useSlice('auth.session', (s) => s?.premium ?? false);
  const [now, setNow] = useState(Date.now);
  const queuedAt = notice.queued_since ? Date.parse(notice.queued_since) : Number.NaN;
  const waiting = notice.kind === 'syncing' && !Number.isNaN(queuedAt);
  const unavailable = notice.kind === 'refused' && notice.error_code === 'unavailable';
  const ticking = waiting || unavailable;

  useVisibleInterval(ticking, () => setNow(Date.now()), WAIT_TICK_MS, true);

  if (notice.kind === 'syncing') {
    const waitedSec = (now - queuedAt) / 1000;
    const note = waiting
      ? t('syncWaitWaiting', { time: syncTimeText(t, waitedSec) })
      : t('libSyncSyncing');
    if (ownedByMe) {
      return (
        <SyncWait
          kind="syncing"
          scope={scope}
          since={notice.waiting_since}
          longAt={notice.long_at}
          note={note}
        />
      );
    }
    return (
      <div data-ui="sync-notice" className="lib-notice">
        <div className="lib-notice__text">
          <p className="lib-notice__title">
            <LoaderIcon size={14} className="sw-spin" /> {note}
          </p>
        </div>
      </div>
    );
  }

  if (notice.kind === 'stalled') {
    const note = t('syncWaitQueueNote');
    if (ownedByMe && !premium) {
      return (
        <SyncWait
          kind="stalled"
          scope={scope}
          since={notice.waiting_since}
          longAt={notice.long_at}
          note={note}
        />
      );
    }
    return (
      <div data-ui="sync-notice" className="lib-notice">
        <div className="lib-notice__text">
          <p className="lib-notice__title">{note}</p>
        </div>
        <HelpLink />
      </div>
    );
  }

  if (notice.kind === 'refused') {
    const code = notice.error_code ?? '';
    const signIn = code === 'auth_required' && ownedByMe;
    const msg =
      code === 'auth_required' && ownedByMe
        ? t('syncRefusedAuthRequired')
        : code === 'not_found'
          ? t('syncRefusedNotFound')
          : code === 'forbidden'
            ? t('syncRefusedForbidden')
            : code === 'unavailable'
              ? t('syncRefusedUnavailable')
              : t('libSyncRefused');
    const retryLeft = (notice.retry_at - now) / 1000;
    const line = unavailable
      ? `${msg} · ${t('syncRetryIn', { time: syncTimeText(t, retryLeft) })}`
      : msg;

    return (
      <div data-ui="sync-notice" className="lib-notice">
        <div className="lib-notice__text">
          <p className="lib-notice__title">{line}</p>
        </div>
        {signIn && (
          <Button
            size="sm"
            variant="primary"
            icon={<LockIcon size={12} />}
            onClick={() =>
              void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
            }
          >
            {t('syncSignIn')}
          </Button>
        )}
      </div>
    );
  }

  return (
    <div data-ui="sync-notice" className="lib-notice">
      <div className="lib-notice__text">
        <p className="lib-notice__title">{t('libSyncFailed')}</p>
      </div>
      {onRetry && (
        <Button size="sm" icon={<RotateCcwIcon size={12} />} onClick={onRetry}>
          {t('retry')}
        </Button>
      )}
    </div>
  );
});

export const WaitStripCard = memo(function WaitStripCard({
  icon,
  title,
  notice,
  scope = 'tracks',
  lead = false,
}: {
  icon: ReactNode;
  title: string;
  notice: LibrarySyncNotice;
  scope?: WaitScope;
  lead?: boolean;
}) {
  const kind = notice.kind === 'stalled' ? 'stalled' : 'syncing';
  return (
    <WaitStrip kind={kind} notice={notice} scope={scope} icon={icon} title={title} lead={lead} />
  );
});

export const ProfileGate = memo(function ProfileGate() {
  const t = useT();
  const online = useSlice('ui.library_layout', (l) => l?.online ?? true);
  const validated = useSlice('auth.session', (s) => s?.validated ?? false);
  const loggedIn = useSlice('auth.session', (s) => s?.logged_in ?? false);
  const [slow, setSlow] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    void validated;
    void loggedIn;
    void attempt;
    if (!online) return;
    setSlow(false);
    const id = window.setTimeout(() => setSlow(true), 10000);
    return () => window.clearTimeout(id);
  }, [online, validated, loggedIn, attempt]);

  if (!online) {
    return (
      <Empty
        icon={<WifiOffIcon size={24} />}
        title={t('libOfflineGate')}
        actionLabel={t('libOpenOffline')}
        onAction={() => navigate('/offline')}
      />
    );
  }

  if (slow) {
    return (
      <Empty
        title={t('libProfileFailed')}
        actionLabel={t('retry')}
        onAction={() => {
          setSlow(false);
          setAttempt((n) => n + 1);
          void rpc('auth.status').catch(() => {});
        }}
      />
    );
  }

  return (
    <div className="lib-gate-skel" aria-hidden="true">
      <Skeleton height={156} radius={22} />
      <Skeleton height={180} radius={22} />
    </div>
  );
});
