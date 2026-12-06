import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { Avatar, Modal, SmartphoneIcon, StarIcon, Switch, UserIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';

const ProfileBlock = memo(function ProfileBlock() {
  const user = useSlice('auth.session', (s) => s?.user ?? null);
  if (!user) return null;
  return (
    <SettingsBlock>
      <div className="set-inline-row" style={{ gap: 12 }}>
        <Avatar src={user.avatar_url} alt={user.username} size={42} />
        <div style={{ minWidth: 0 }}>
          <div style={{ fontSize: 14, fontWeight: 600 }}>{user.username}</div>
          <div className="set-muted">{(user.permalink_url ?? '').replace(/^https?:\/\//, '')}</div>
        </div>
      </div>
    </SettingsBlock>
  );
});

const SyncRow = memo(function SyncRow() {
  const t = useT();
  const phase = useSlice('library.sync', (s) => s?.phase ?? 'synced');
  const tone =
    phase === 'synced' ? 'ok' : phase === 'syncing' || phase === 'delayed' ? 'warn' : 'bad';
  return (
    <SettingsRow title={t('stSyncTitle')}>
      <div className="set-inline-row">
        <SettingsChip tone={tone}>{phase}</SettingsChip>
        {phase !== 'synced' && phase !== 'syncing' && (
          <SettingsButton
            label={t('retry')}
            onClick={() => void rpc('library.sync_retry', {}).catch(() => {})}
          />
        )}
      </div>
    </SettingsRow>
  );
});

const MobileAccessRow = memo(function MobileAccessRow() {
  const t = useT();
  const linked = useSlice('link.mobile', (s) => s?.linked ?? false);
  const uqOptIn = useSlice('link.mobile', (s) => s?.uqOptIn ?? false);
  const goPlus = useSlice('link.mobile', (s) => s?.uq ?? false);

  return (
    <>
      <SettingsRow title={t('stMobileAccess')}>
        <div className="set-inline-row">
          <span
            data-ui="mobile-access-badge"
            data-state={linked ? 'linked' : 'unlinked'}
            className="set-chip"
            data-tone={linked ? 'ok' : undefined}
          >
            {linked ? t('stMobileLinked') : t('stMobileUnlinked')}
          </span>
          {linked ? (
            <SettingsButton
              tone="danger"
              label={t('stMobileUnlink')}
              onClick={() => void rpc('link.mobile_unlink').catch(() => {})}
            />
          ) : (
            <SettingsButton
              tone="accent"
              label={t('stMobileLink')}
              onClick={() => void rpc('link.phone_open').catch(() => {})}
            />
          )}
        </div>
      </SettingsRow>
      {linked && (
        <SettingsRow title={t('stGoPlusUq')} desc={goPlus ? t('stGoPlusUqDesc') : undefined}>
          <Switch
            checked={uqOptIn}
            label={t('stGoPlusUq')}
            onChange={(next) => void rpc('link.mobile_set_uq', { opt_in: next }).catch(() => {})}
          />
        </SettingsRow>
      )}
    </>
  );
});

const StarStatusRow = memo(function StarStatusRow() {
  const t = useT();
  const isPremium = useSlice('auth.session', (s) => s?.premium ?? false);
  const subPremium = useSlice('pay.subscription', (s) => s?.premium ?? false);
  const active = isPremium || subPremium;

  return (
    <SettingsRow
      title={
        <span className="set-inline-row">
          <StarIcon size={15} filled={active} />
          <span>{t('stStarStatus')}</span>
        </span>
      }
    >
      <div className="set-inline-row">
        <SettingsChip tone={active ? 'ok' : undefined}>
          {active ? t('stStarActive') : 'Free'}
        </SettingsChip>
        <SettingsButton label={t('open')} onClick={() => navigate('/star')} />
      </div>
    </SettingsRow>
  );
});

const QrTransferModal = memo(function QrTransferModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  const status = useSlice('link.qr', (s) => s?.status ?? 'idle');
  const payload = useSlice('link.qr', (s) => s?.payload ?? null);

  return (
    <Modal open={open} title={t('stQrTransfer')} closeLabel={t('close')} onClose={onClose}>
      <div data-ui="mobile-link" style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
        <div data-ui="mobile-link-status" className="set-chip">
          {status}
        </div>
        {payload && (
          <code className="set-mono" style={{ wordBreak: 'break-all' }}>
            {payload}
          </code>
        )}
      </div>
    </Modal>
  );
});

export const AccountSection = memo(function AccountSection() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? false);
  const [qrOpen, setQrOpen] = useState(false);

  const openQr = () => {
    setQrOpen(true);
    void rpc('link.qr_start', { mode: 'push', plain: false }).catch(() => {});
  };

  const closeQr = () => {
    setQrOpen(false);
    void rpc('link.qr_stop').catch(() => {});
  };

  if (!loggedIn) {
    return (
      <SettingsCard
        title={t('stAccount')}
        icon={<UserIcon size={17} />}
        action={
          <SettingsButton
            tone="accent"
            label={t('stSignIn')}
            onClick={() => {
              void rpc('api.set_offline_bypass', { enabled: false }).catch(() => {});
              void rpc('login.start', { plain: false, sealed_only: false }).catch(() => {});
            }}
          />
        }
      />
    );
  }

  return (
    <SettingsCard title={t('stAccount')} icon={<UserIcon size={17} />}>
      <ProfileBlock />
      <SyncRow />
      <MobileAccessRow />
      <StarStatusRow />
      <SettingsBlock>
        <div className="set-inline-row" style={{ justifyContent: 'space-between' }}>
          <SettingsButton
            icon={<SmartphoneIcon size={14} />}
            label={t('stQrTransfer')}
            onClick={openQr}
          />
          <SettingsButton
            tone="danger"
            label={t('stSignOut')}
            onClick={() => void rpc('auth.logout').catch(() => {})}
          />
        </div>
      </SettingsBlock>
      <QrTransferModal open={qrOpen} onClose={closeQr} />
    </SettingsCard>
  );
});
