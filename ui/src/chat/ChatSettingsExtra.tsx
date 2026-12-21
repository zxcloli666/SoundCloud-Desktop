import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatSettings as ChatSettingsData } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { SettingsButton, SettingsCard, SettingsRow } from '../settings/primitives';
import {
  Avatar,
  BanIcon,
  Button,
  FileTextIcon,
  formatBytes,
  HotkeyRecorder,
  ImageIcon,
  KeyRoundIcon,
  MiniPlayerIcon,
  RotateCcwIcon,
  ShieldIcon,
} from '../ui';
import { keyStorageKey, openUserProfile } from './format';
import { ResetKeysDialog } from './KeychainCard';
import { QuotaRing } from './storage/QuotaRing';

export const DockHotkeyCard = memo(function DockHotkeyCard() {
  const t = useT();
  const hotkey = useSlice('ui.chat_dock', (d) => d?.hotkey ?? '');
  const defaultHotkey = useSlice('ui.chat_dock', (d) => d?.default_hotkey ?? '');

  return (
    <SettingsCard
      title={t('chSetDockTitle')}
      icon={<MiniPlayerIcon size={17} />}
      action={
        defaultHotkey && hotkey !== defaultHotkey ? (
          <Button
            variant="default"
            size="xs"
            icon={<RotateCcwIcon size={12} />}
            onClick={() => void rpc('chat.dock_hotkey', { hotkey: defaultHotkey }).catch(() => {})}
          >
            {t('chSetDockReset')}
          </Button>
        ) : undefined
      }
    >
      <SettingsRow title={t('chSetDockHotkey')}>
        <HotkeyRecorder
          value={hotkey}
          ariaLabel={t('chSetDockHotkey')}
          placeholder={t('stHotkeysUnset')}
          recordingLabel={t('stHotkeysPress')}
          onChange={(next) => void rpc('chat.dock_hotkey', { hotkey: next }).catch(() => {})}
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const KeysCard = memo(function KeysCard() {
  const t = useT();
  const storage = useSlice('ui.chat_shell', (s) => s?.key_storage ?? 'os');
  const os = useSlice('ui.chat_shell', (s) => s?.os ?? 'linux');

  return (
    <SettingsCard title={t('chSetKeysTitle')} icon={<KeyRoundIcon size={17} />}>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
        <div
          data-ui="chat-keys-storage"
          data-storage={storage}
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 12,
            borderRadius: 12,
            background: 'var(--set-well)',
            padding: '12px 14px',
          }}
        >
          {storage === 'file' ? <FileTextIcon size={15} /> : <ShieldIcon size={15} />}
          <span style={{ fontSize: 13, fontWeight: 600 }}>{t(keyStorageKey(storage, os))}</span>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: 14 }}>
          <span className="ch-card__hint" style={{ flex: 1 }}>
            {t('chSetKeysResetHint')}
          </span>
          <Button
            variant="danger"
            size="xs"
            data-ui="chat-keys-reset-open"
            icon={<RotateCcwIcon size={12} />}
            onClick={() => void rpc('ui.chat_reset_open').catch(() => {})}
          >
            {t('chSetKeysReset')}
          </Button>
        </div>
      </div>
      <ResetKeysDialog />
    </SettingsCard>
  );
});

export const BlockedCard = memo(function BlockedCard({
  blocked,
}: {
  blocked: ChatSettingsData['blocked'];
}) {
  const t = useT();
  return (
    <SettingsCard title={t('chSetBlockedTitle')} icon={<BanIcon size={17} />}>
      {blocked.length === 0 ? (
        <p className="ch-card__hint">{t('chSetBlockedEmpty')}</p>
      ) : (
        <div
          style={{
            display: 'flex',
            maxHeight: 320,
            flexDirection: 'column',
            gap: 6,
            overflowY: 'auto',
          }}
        >
          {blocked.map((user) => (
            <div
              key={user.id}
              style={{ display: 'flex', alignItems: 'center', gap: 10, padding: '4px 0' }}
            >
              <button
                type="button"
                aria-label={t('chProfile')}
                onClick={() => openUserProfile(user.id)}
                style={{
                  display: 'flex',
                  minWidth: 0,
                  flex: 1,
                  cursor: 'pointer',
                  alignItems: 'center',
                  gap: 10,
                  border: 0,
                  background: 'transparent',
                  padding: 0,
                  textAlign: 'left',
                  color: 'inherit',
                }}
              >
                <Avatar src={user.avatar_url} alt={user.name} size={32} />
                <span className="ch-row__title">
                  <StyledNick userId={user.id} name={user.name} compact />
                </span>
              </button>
              <Button
                variant="default"
                size="xs"
                onClick={() => void rpc('chat.unblock', { user_id: user.id }).catch(() => {})}
              >
                {t('chSetBlockedUnblock')}
              </Button>
            </div>
          ))}
        </div>
      )}
    </SettingsCard>
  );
});

export const StorageEntryCard = memo(function StorageEntryCard() {
  const t = useT();
  const lang = useLang();
  const meter = useSlice('ui.chat_storage_meter', (m) => m);
  if (!meter?.enabled) return null;

  return (
    <div data-ui="chat-storage-entry">
      <SettingsCard title={t('chStorageTitle')} icon={<ImageIcon size={17} />}>
        <SettingsRow
          title={t('chStorageLine')}
          desc={
            meter.quota > 0
              ? t('chStorageUsed', {
                  used: formatBytes(meter.used, lang),
                  quota: formatBytes(meter.quota, lang),
                })
              : undefined
          }
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            {meter.quota > 0 && (
              <QuotaRing
                shareMilli={meter.share_milli}
                tone={meter.ring_tone}
                heat={meter.ring_heat}
                size={28}
                stroke={2.6}
              />
            )}
            <SettingsButton label={t('chStorageOpen')} onClick={() => navigate('/chats/storage')} />
          </div>
        </SettingsRow>
      </SettingsCard>
    </div>
  );
});
