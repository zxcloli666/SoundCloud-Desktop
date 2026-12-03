import { memo, type ReactNode, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { LibrarySyncNotice } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import { Button, Empty, formatTime, Skeleton, WifiOffIcon } from '../ui';
import './LibraryNotices.css';

export const SyncNoticeCard = memo(function SyncNoticeCard({
  notice,
  onRetry,
}: {
  notice: LibrarySyncNotice;
  onRetry?: () => void;
}) {
  const t = useT();
  const title =
    notice.kind === 'syncing'
      ? t('libSyncSyncing')
      : notice.kind === 'stalled'
        ? t('libSyncStalled')
        : notice.kind === 'refused'
          ? t('libSyncRefused')
          : t('libSyncFailed');
  const queueHint =
    notice.ahead != null && notice.etaSeconds != null
      ? t('libSyncQueue', { ahead: notice.ahead, eta: formatTime(notice.etaSeconds) })
      : undefined;

  return (
    <div data-ui="sync-notice" className="lib-notice">
      <div className="lib-notice__text">
        <p className="lib-notice__title">{title}</p>
        {queueHint && <p className="lib-notice__hint">{queueHint}</p>}
      </div>
      {notice.kind === 'refused' ? (
        <Button
          size="sm"
          variant="primary"
          onClick={() =>
            void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {})
          }
        >
          {t('signIn')}
        </Button>
      ) : (
        onRetry && (
          <Button size="sm" onClick={onRetry}>
            {t('retry')}
          </Button>
        )
      )}
    </div>
  );
});

export const WaitStripCard = memo(function WaitStripCard({
  icon,
  title,
  notice,
  lead = false,
}: {
  icon: ReactNode;
  title: string;
  notice: LibrarySyncNotice;
  lead?: boolean;
}) {
  const t = useT();
  const stage = lead ? 'long' : 'calm';
  const kind = notice.kind === 'stalled' ? 'stalled' : 'syncing';
  const sub =
    notice.ahead != null && notice.etaSeconds != null
      ? t('libSyncQueue', { ahead: notice.ahead, eta: formatTime(notice.etaSeconds) })
      : kind === 'stalled'
        ? t('libSyncStalled')
        : t('libSyncSyncing');

  return (
    <div data-ui="sync-wait" data-stage={stage} data-kind={kind} className="lib-wait">
      <span className="lib-wait__ico" aria-hidden="true">
        {icon}
      </span>
      <div className="lib-wait__body">
        <p className="lib-wait__title">{title}</p>
        <p className="lib-wait__sub">{sub}</p>
        <div
          data-ui="sync-wait-progress"
          data-lane={notice.lane ?? 'read'}
          className="lib-wait__bar"
        />
      </div>
    </div>
  );
});

export const ProfileGate = memo(function ProfileGate() {
  const t = useT();
  const online = useSlice('ui.library_layout', (l) => l?.online ?? true);
  const [slow, setSlow] = useState(false);

  useEffect(() => {
    if (!online) return;
    const id = window.setTimeout(() => setSlow(true), 4000);
    return () => window.clearTimeout(id);
  }, [online]);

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
        onAction={() => void rpc('auth.status').catch(() => {})}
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
