import { memo, useCallback, useState } from 'react';
import { QrLinkSheet } from '../../auth';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { GoPlusUqRow, MobileAccessRow } from '../../mobile-link';
import { NickStyleEditor } from '../../nick/NickStyleEditor';
import { openStar } from '../../star';
import { SyncStatusRow } from '../../sync';
import { TagPicker } from '../../tags/TagPicker';
import { Avatar, SmartphoneIcon, SparklesIcon, StarIcon, UserIcon } from '../../ui';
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
    <>
      <SettingsCard title={t('stAccount')} icon={<UserIcon size={17} />}>
        <ProfileBlock />
        <SyncStatusRow />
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
      <SettingsCard
        title={t('shopTagsCardTitle')}
        icon={<SparklesIcon size={17} />}
        action={
          <SettingsButton label={t('shopOpenStore')} onClick={() => openStar({ tab: 'tags' })} />
        }
      >
        <SettingsBlock>
          <TagPicker showEmptyHint />
        </SettingsBlock>
      </SettingsCard>
      <SettingsCard title="Стиль ника STAR" icon={<SparklesIcon size={17} />}>
        <SettingsBlock>
          <NickStyleEditor />
        </SettingsBlock>
      </SettingsCard>
    </>
  );
});
