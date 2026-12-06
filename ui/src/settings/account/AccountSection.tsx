import { memo, useCallback, useState } from 'react';
import { QrLinkSheet } from '../../auth';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { GoPlusUqRow, MobileAccessRow } from '../../mobile-link';
import { navigate } from '../../router';
import { Avatar, SmartphoneIcon, StarIcon, UserIcon } from '../../ui';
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

export const AccountSection = memo(function AccountSection() {
  const t = useT();
  const loggedIn = useSlice('auth.session', (s) => s?.loggedIn ?? false);
  const [qrOpen, setQrOpen] = useState(false);

  const openQr = useCallback(() => setQrOpen(true), []);
  const closeQr = useCallback(() => setQrOpen(false), []);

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
      <GoPlusUqRow />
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
      <QrLinkSheet open={qrOpen} mode="push" onClose={closeQr} />
    </SettingsCard>
  );
});
