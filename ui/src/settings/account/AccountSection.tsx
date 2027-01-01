import { memo, useCallback, useEffect, useState } from 'react';
import { QrLinkSheet } from '../../auth';
import { rpc, useCapabilities, useSlice } from '../../core';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { openStar } from '../../star';
import { Avatar, PaletteIcon, SmartphoneIcon, StarIcon, UserIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
} from '../primitives';
import { DeleteAccountCard } from './DeleteAccountCard';
import { ProfileEditModal } from './ProfileEditModal';
import { ProvidersCard } from './ProvidersCard';
import { SoundCloudCard } from './SoundCloudCard';
import './AccountSection.css';

const ProfileBlock = memo(function ProfileBlock({ onEdit }: { onEdit: () => void }) {
  const t = useT();
  const user = useSlice('auth.session', (s) => s?.user ?? null);
  const account = useSlice('auth.account', (a) => a);
  if (!user) return null;

  const displayName = account?.username || user.username;
  const avatarUrl = account?.avatar_url ?? user.avatar_url;
  const sub = account?.handle
    ? `@${account.handle}`
    : (user.permalink_url ?? '').replace(/^https?:\/\//, '');

  return (
    <SettingsBlock mark="settings-row">
      <div className="set-inline-row" style={{ justifyContent: 'space-between', gap: 12 }}>
        <div className="set-inline-row" style={{ gap: 12, minWidth: 0 }}>
          <Avatar src={avatarUrl} alt={displayName} size={42} />
          <div style={{ minWidth: 0 }}>
            <div style={{ fontSize: 14, fontWeight: 600 }}>
              <StyledNick userId={user.urn} name={displayName} compact />
            </div>
            {sub && <div className="set-muted">{sub}</div>}
          </div>
        </div>
        <SettingsButton label={t('accEditBtn')} onClick={onEdit} />
      </div>
    </SettingsBlock>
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
        <SettingsButton label={t('open')} onClick={() => openStar()} />
      </div>
    </SettingsRow>
  );
});

const ProfileStyleRow = memo(function ProfileStyleRow() {
  const t = useT();
  return (
    <SettingsRow
      title={
        <span className="set-inline-row">
          <PaletteIcon size={15} />
          <span>{t('styleAccountRowTitle')}</span>
        </span>
      }
      desc={t('styleAccountRowDesc')}
    >
      <SettingsButton label={t('open')} onClick={() => openStar({ tab: 'style' })} />
    </SettingsRow>
  );
});

export const AccountSection = memo(function AccountSection() {
  const t = useT();
  const caps = useCapabilities();
  const loggedIn = useSlice('auth.session', (s) => s?.logged_in ?? false);
  const accountLoaded = useSlice('auth.account', (a) => a?.loaded ?? false);
  const [qrOpen, setQrOpen] = useState(false);
  const [editOpen, setEditOpen] = useState(false);

  useEffect(() => {
    if (loggedIn && !accountLoaded) {
      void rpc('auth.account_refresh').catch(() => {});
    }
  }, [loggedIn, accountLoaded]);

  const openQr = useCallback(() => setQrOpen(true), []);
  const closeQr = useCallback(() => setQrOpen(false), []);
  const openEdit = useCallback(() => setEditOpen(true), []);
  const closeEdit = useCallback(() => setEditOpen(false), []);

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
      <ProfileBlock onEdit={openEdit} />
      <SoundCloudCard />
      <ProvidersCard />
      {caps.payments && <StarStatusRow />}
      {caps.payments && <ProfileStyleRow />}
      <DeleteAccountCard />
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
      <ProfileEditModal open={editOpen} onClose={closeEdit} />
    </SettingsCard>
  );
});
