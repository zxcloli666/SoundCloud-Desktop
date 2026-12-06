import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { Device, DmPolicy, PreviewMode } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { ChatsIcon, formatBytes, Switch } from '../../ui';
import { eventToAccelerator, HotkeyCaps } from '../general/HotkeysCard';
import {
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const EMPTY_DEVICES: Device[] = [];

export const ChatsSection = memo(function ChatsSection() {
  const t = useT();
  const cs = useSlice('chat.settings', (s) => s);
  const notify = useSlice('chat.notify', (n) => n);
  const dockHotkey = useSlice('chat.dock', (d) => d?.hotkey ?? '');
  const devices = useSlice('chat.devices', (d) => d?.list ?? EMPTY_DEVICES);
  const storageUsed = useSlice('chat.storage', (s) => s?.used ?? 0);
  const storageQuota = useSlice('chat.storage', (s) => s?.quota ?? 0);
  const keyStorage = useSlice('keychain.status', (k) => k?.storage ?? 'os');
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        setRecording(false);
        return;
      }
      const acc = eventToAccelerator(e);
      if (!acc) return;
      void rpc('chat.dock_hotkey', { hotkey: acc }).catch(() => {});
      setRecording(false);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [recording]);

  const patchSettings = (patch: {
    dmPolicy?: DmPolicy;
    readReceipts?: boolean;
    typing?: boolean;
    presenceShare?: boolean;
  }) => {
    void rpc('chat.settings_put', {
      patch: {
        dmPolicy: patch.dmPolicy ?? null,
        readReceipts: patch.readReceipts ?? null,
        typing: patch.typing ?? null,
        presenceShare: patch.presenceShare ?? null,
      },
    }).catch(() => {});
  };

  const patchNotify = (next: Partial<NonNullable<typeof notify>>) => {
    const base = notify ?? {
      enabled: true,
      preview: 'full' as PreviewMode,
      sound: true,
      streamMode: false,
    };
    void rpc('chat.notify_put', { prefs: { ...base, ...next } }).catch(() => {});
  };

  return (
    <>
      <SettingsCard title={t('stChatWho')} icon={<ChatsIcon size={17} />}>
        <SettingsRow title={t('stChatWho')}>
          <SettingsSegmented<DmPolicy>
            value={cs?.dmPolicy ?? 'everyone'}
            options={[
              { id: 'everyone', label: 'Everyone' },
              { id: 'following', label: 'Following' },
              { id: 'nobody', label: 'Nobody' },
            ]}
            onChange={(dmPolicy) => patchSettings({ dmPolicy })}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stChatVis')} icon={<ChatsIcon size={17} />}>
        <SettingsRow title={t('stChatPresence')}>
          <Switch
            checked={cs?.presenceShare ?? true}
            label={t('stChatPresence')}
            onChange={(presenceShare) => patchSettings({ presenceShare })}
          />
        </SettingsRow>
        <SettingsRow title={t('stChatReceipts')}>
          <Switch
            checked={cs?.readReceipts ?? true}
            label={t('stChatReceipts')}
            onChange={(readReceipts) => patchSettings({ readReceipts })}
          />
        </SettingsRow>
        <SettingsRow title={t('stChatTyping')}>
          <Switch
            checked={cs?.typing ?? true}
            label={t('stChatTyping')}
            onChange={(typing) => patchSettings({ typing })}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stChatNotify')} icon={<ChatsIcon size={17} />}>
        <SettingsRow title={t('stChatNotify')}>
          <Switch
            checked={notify?.enabled ?? true}
            label={t('stChatNotify')}
            onChange={(enabled) => patchNotify({ enabled })}
          />
        </SettingsRow>
        <SettingsRow title="Preview">
          <SettingsSegmented<PreviewMode>
            value={notify?.preview ?? 'full'}
            options={[
              { id: 'full', label: 'Full' },
              { id: 'name_only', label: 'Name' },
              { id: 'hidden', label: 'Hidden' },
            ]}
            onChange={(preview) => patchNotify({ preview })}
          />
        </SettingsRow>
        <SettingsRow title="Stream mode">
          <Switch
            checked={notify?.streamMode ?? false}
            label="Stream mode"
            onChange={(streamMode) => patchNotify({ streamMode })}
          />
        </SettingsRow>
        <SettingsRow title="Sound">
          <Switch
            checked={notify?.sound ?? true}
            label="Sound"
            onChange={(sound) => patchNotify({ sound })}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stChatDockHotkey')} icon={<ChatsIcon size={17} />}>
        <SettingsRow title={t('stChatDockHotkey')}>
          <button
            type="button"
            className="set-btn"
            data-tone={recording ? 'accent' : undefined}
            onClick={() => setRecording((v) => !v)}
          >
            {recording ? (
              t('stHotkeysPress')
            ) : dockHotkey ? (
              <HotkeyCaps value={dockHotkey} />
            ) : (
              t('stHotkeysUnset')
            )}
          </button>
        </SettingsRow>
      </SettingsCard>

      <SettingsCard
        title={t('stChatKeys')}
        icon={<ChatsIcon size={17} />}
        action={
          <span data-ui="chat-keys-storage" data-storage={keyStorage} className="set-chip">
            {keyStorage}
          </span>
        }
      >
        <div data-ui="chat-storage-entry">
          <SettingsRow
            title={t('stTabStorage')}
            desc={`${formatBytes(storageUsed)} / ${formatBytes(storageQuota)}`}
          >
            <SettingsButton label={t('open')} onClick={() => navigate('/chats/storage')} />
          </SettingsRow>
        </div>
        {devices.map((dev) => (
          <SettingsRow key={dev.id} title={dev.name} desc={`${dev.platform} · ${dev.appVersion}`}>
            <SettingsChip tone={dev.current ? 'ok' : undefined}>
              {dev.current ? 'This device' : dev.status}
            </SettingsChip>
          </SettingsRow>
        ))}
      </SettingsCard>
    </>
  );
});
