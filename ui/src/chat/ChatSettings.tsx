import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatSettings as ChatSettingsData, DmPolicy, PreviewMode } from '../core/gen/rpc';
import { useT } from '../i18n';
import { SettingsCard, SettingsRow, SettingsSegmented } from '../settings/primitives';
import {
  BellIcon,
  ChatsIcon,
  CheckCheckIcon,
  EyeIcon,
  HeadphonesIcon,
  KeyboardIcon,
  MessageCircleIcon,
  ShieldIcon,
  Switch,
} from '../ui';
import { ChatGate } from './ChatGate';
import { BlockedCard, DockHotkeyCard, KeysCard, StorageEntryCard } from './ChatSettingsExtra';
import { DevicesCard } from './DevicesCard';
import { ForbiddenGrid, PolicyLadder, PrivacyNote } from './ReportSheet';
import './chat-gate.css';
import './chat-devices.css';

const PrivacyCards = memo(function PrivacyCards({ settings }: { settings: ChatSettingsData }) {
  const t = useT();
  const patch = (next: {
    dmPolicy?: DmPolicy;
    readReceipts?: boolean;
    typing?: boolean;
    presenceShare?: boolean;
  }) => {
    void rpc('chat.settings_put', {
      patch: {
        dmPolicy: next.dmPolicy ?? null,
        readReceipts: next.readReceipts ?? null,
        typing: next.typing ?? null,
        presenceShare: next.presenceShare ?? null,
      },
    }).catch(() => {});
  };

  const hintKey =
    settings.dmPolicy === 'following'
      ? 'chSetWhoHintFollowing'
      : settings.dmPolicy === 'nobody'
        ? 'chSetWhoHintNobody'
        : 'chSetWhoHintEveryone';

  return (
    <>
      <SettingsCard title={t('chSetWhoTitle')} icon={<MessageCircleIcon size={17} />}>
        <SettingsSegmented<DmPolicy>
          value={settings.dmPolicy}
          options={[
            { id: 'everyone', label: t('chSetWhoEveryone') },
            { id: 'following', label: t('chSetWhoFollowing') },
            { id: 'nobody', label: t('chSetWhoNobody') },
          ]}
          onChange={(dmPolicy) => patch({ dmPolicy })}
        />
        <p className="ch-card__hint" style={{ marginTop: 10 }}>
          {t(hintKey)}
        </p>
      </SettingsCard>

      <SettingsCard title={t('chSetVisTitle')} icon={<EyeIcon size={17} />}>
        <SettingsRow
          title={
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
              <HeadphonesIcon size={14} />
              {t('chSetVisPresence')}
            </span>
          }
          desc={t('chSetVisPresenceHint')}
        >
          <Switch
            checked={settings.presenceShare}
            label={t('chSetVisPresence')}
            onChange={(presenceShare) => patch({ presenceShare })}
          />
        </SettingsRow>
        <SettingsRow
          title={
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
              <CheckCheckIcon size={14} />
              {t('chSetVisReceipts')}
            </span>
          }
        >
          <Switch
            checked={settings.readReceipts}
            label={t('chSetVisReceipts')}
            onChange={(readReceipts) => patch({ readReceipts })}
          />
        </SettingsRow>
        <SettingsRow
          title={
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
              <KeyboardIcon size={14} />
              {t('chSetVisTyping')}
            </span>
          }
        >
          <Switch
            checked={settings.typing}
            label={t('chSetVisTyping')}
            onChange={(typing) => patch({ typing })}
          />
        </SettingsRow>
      </SettingsCard>
    </>
  );
});

const ChatNotifyCard = memo(function ChatNotifyCard() {
  const t = useT();
  const notify = useSlice('chat.notify', (n) => n);
  const prefs = notify ?? {
    enabled: true,
    preview: 'full' as PreviewMode,
    sound: true,
    inAppSound: false,
    streamMode: false,
  };

  const set = (next: Partial<typeof prefs>) => {
    void rpc('chat.notify_put', { prefs: { ...prefs, ...next } }).catch(() => {});
  };

  return (
    <SettingsCard
      title={t('chSetNotifTitle')}
      icon={<BellIcon size={17} />}
      action={
        <Switch
          checked={prefs.enabled}
          label={t('chSetNotifTitle')}
          onChange={(enabled) => set({ enabled })}
        />
      }
    >
      <div
        style={{
          opacity: prefs.enabled ? 1 : 0.45,
          pointerEvents: prefs.enabled ? 'auto' : 'none',
        }}
      >
        <SettingsRow title={t('chSetNotifPreview')}>
          <SettingsSegmented<PreviewMode>
            value={prefs.preview}
            options={[
              { id: 'full', label: t('chSetNotifPrevFull') },
              { id: 'name_only', label: t('chSetNotifPrevName') },
              { id: 'hidden', label: t('chSetNotifPrevHidden') },
            ]}
            onChange={(preview) => set({ preview })}
          />
        </SettingsRow>
        <SettingsRow title={t('chSetNotifStream')} desc={t('chSetNotifStreamHint')}>
          <Switch
            checked={prefs.streamMode}
            label={t('chSetNotifStream')}
            onChange={(streamMode) => set({ streamMode })}
          />
        </SettingsRow>
        <SettingsRow title={t('chSetNotifSound')}>
          <Switch
            checked={prefs.sound}
            label={t('chSetNotifSound')}
            onChange={(sound) => set({ sound })}
          />
        </SettingsRow>
        <div
          style={{
            opacity: prefs.sound ? 1 : 0.45,
            pointerEvents: prefs.sound ? 'auto' : 'none',
          }}
        >
          <SettingsRow
            title={t('chSetNotifInAppSound')}
            desc={t('chSetNotifInAppSoundHint')}
          >
            <Switch
              checked={prefs.inAppSound}
              label={t('chSetNotifInAppSound')}
              onChange={(inAppSound) => set({ inAppSound })}
            />
          </SettingsRow>
        </div>
      </div>
    </SettingsCard>
  );
});

export const ChatSettings = memo(function ChatSettings() {
  const t = useT();
  const shown = useSlice('ui.chat_shell', (s) => s?.settingsShown ?? false);
  const ready = useSlice('ui.chat_shell', (s) => s?.phase === 'ready');
  const settings = useSlice('chat.settings', (s) => s);

  if (!shown) {
    return (
      <SettingsCard
        title={t('chSetTitle')}
        desc={t('chSetUnavailable')}
        icon={<ChatsIcon size={17} />}
      >
        {null}
      </SettingsCard>
    );
  }

  return (
    <>
      <ChatGate loading={null}>{settings && <PrivacyCards settings={settings} />}</ChatGate>
      <ChatNotifyCard />
      <DockHotkeyCard />
      {ready && <DevicesCard />}
      {ready && <KeysCard />}
      {ready && settings && <BlockedCard blocked={settings.blocked} />}
      {ready && <StorageEntryCard />}
      <SettingsCard title={t('chSetPolicyTitle')} icon={<ShieldIcon size={17} />}>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <ForbiddenGrid />
          <PolicyLadder />
          <PrivacyNote />
        </div>
      </SettingsCard>
    </>
  );
});
