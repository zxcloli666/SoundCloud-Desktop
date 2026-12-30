import { memo } from 'react';
import { APP_LINKS, rpc, useCapabilities, useSlice } from '../core';
import type { HostVerdict } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import {
  ActivityIcon,
  CloseIcon,
  DownloadIcon,
  GlobeIcon,
  Modal,
  OpenExternalIcon,
  RefreshIcon,
  StarIcon,
  WifiOffIcon,
} from '../ui';
import { IconTile } from './IconTile';
import { RemoteCheck } from './RemoteCheck';
import './HostStatus.css';
import './HostStatusRemote.css';

type OutageKind = 'starOffer' | 'allDown' | 'blocked' | 'reachable';

const COPY: Record<OutageKind, { title: MessageKey; body: MessageKey }> = {
  starOffer: { title: 'hsStarOfferTitle', body: 'hsStarOfferBody' },
  allDown: { title: 'hsAllDownTitle', body: 'hsAllDownBody' },
  blocked: { title: 'hsBlockedTitle', body: 'hsBlockedBody' },
  reachable: { title: 'hsReachableTitle', body: 'hsReachableBody' },
};

function copyKind(allDown: boolean, routeBlocked: boolean, remote: HostVerdict): OutageKind {
  if (!allDown) return 'starOffer';
  if (remote === 'up') return 'reachable';
  if (remote === 'down') return 'allDown';
  return routeBlocked ? 'blocked' : 'allDown';
}

function ExtLink({ href, label }: { href: string; label: string }) {
  return (
    <button
      type="button"
      onClick={() => void rpc('opener.open_url', { url: href }).catch(() => {})}
      className="hs-link"
    >
      {label}
      <OpenExternalIcon size={10} />
    </button>
  );
}

const HostStatusModalOpen = memo(function HostStatusModalOpen() {
  const t = useT();
  const caps = useCapabilities();
  const failover = useSlice('api.hosts', (h) => h?.failover ?? 'none');
  const probing = useSlice('api.hosts', (h) => h?.probing ?? false);
  const routeBlocked = useSlice('api.hosts', (h) => h?.route_blocked ?? false);
  const remote = useSlice('api.hosts', (h) => h?.remote ?? 'unknown');
  const loggedIn = useSlice('auth.session', (s) => s?.logged_in ?? false);

  const allDown = failover === 'all_down';
  const kind = copyKind(allDown, routeBlocked, remote);

  const dismiss = () => void rpc('api.dismiss_modal').catch(() => {});

  const goOffline = () => {
    if (!loggedIn) void rpc('api.set_offline_bypass', { enabled: true }).catch(() => {});
    dismiss();
    navigate('/offline', true);
  };

  const goBuyStar = () => {
    dismiss();
    navigate('/star');
  };

  const openNetCheck = () => {
    dismiss();
    void rpc('ui.netcheck_open').catch(() => {});
  };

  return (
    <Modal open closeLabel={t('close')} onClose={dismiss} width={410} bare zIndex={95}>
      <div className="hs-modal">
        <button type="button" onClick={dismiss} aria-label={t('close')} className="hs-close">
          <CloseIcon size={14} />
        </button>

        <div className="hst-head">
          <IconTile>
            {kind === 'reachable' ? (
              <span className="hs-icon--ok">
                <GlobeIcon size={24} />
              </span>
            ) : allDown ? (
              <span className="hs-icon--muted">
                <WifiOffIcon size={24} />
              </span>
            ) : (
              <span className="hs-icon--star">
                <StarIcon size={24} filled />
              </span>
            )}
          </IconTile>

          <h2 className="hs-title">{t(COPY[kind].title)}</h2>
          <p className="hs-body">{t(COPY[kind].body)}</p>
          {allDown && <RemoteCheck verdict={remote} />}
          {!allDown && <p className="hs-how">{t('hsStarOfferHow')}</p>}

          <div className="hs-links">
            {!allDown && <ExtLink href={APP_LINKS.boosty} label={t('hsGoBoosty')} />}
            {allDown && <ExtLink href={APP_LINKS.status} label={t('hsActStatusPage')} />}
            <ExtLink href={APP_LINKS.discord} label={t('hsGoDiscord')} />
          </div>
        </div>

        <div className="hst-actions">
          {!allDown && loggedIn && caps.payments && (
            <button type="button" onClick={goBuyStar} className="hs-btn-primary">
              <StarIcon size={14} filled />
              {t('hsActBuyStar')}
            </button>
          )}
          <button
            type="button"
            onClick={goOffline}
            className={allDown ? 'hs-btn-primary' : 'hs-btn-sec'}
          >
            <DownloadIcon size={14} />
            {t('hsActOffline')}
          </button>
          <button type="button" onClick={openNetCheck} className="hs-btn-sec">
            <ActivityIcon size={13} />
            {t('ncOpen')}
          </button>
          <button
            type="button"
            onClick={() => void rpc('api.probe', { force: true }).catch(() => {})}
            disabled={probing}
            className="hs-btn-sec"
          >
            <span className={probing ? 'kc-spin' : undefined}>
              <RefreshIcon size={12} />
            </span>
            {t('hsActRetry')}
          </button>
        </div>
      </div>
    </Modal>
  );
});

export const HostStatusModal = memo(function HostStatusModal() {
  const open = useSlice('api.hosts', (h) =>
    Boolean(h && (h.failover === 'star_offer' || h.failover === 'all_down') && !h.modal_dismissed),
  );
  const recoveryModal = useSlice('auth.session', (s) => s?.recovery.phase === 'modal');

  if (!open || recoveryModal) return null;
  return (
    <ProfileScope id="host-modal">
      <HostStatusModalOpen />
    </ProfileScope>
  );
});
