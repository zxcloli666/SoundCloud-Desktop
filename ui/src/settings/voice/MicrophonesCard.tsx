import { memo, type ReactNode, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceEchoMode, VoiceListenMode, VoiceMicItemUi } from '../../core/gen/rpc';
import { usePageVisible } from '../../core/visibility';
import { useT } from '../../i18n';
import {
  AudioLinesIcon,
  MicIcon,
  ShieldAlertIcon,
  Switch,
  SyncIcon,
  TriangleAlertIcon,
} from '../../ui';
import { useLevelDrive, useVoiceMeter } from '../../voice/level';
import { SettingsButton, SettingsCard, SettingsSegmented } from '../primitives';
import { VoiceEmpty, VoicePill } from './Block';
import { BluetoothIcon, CableIcon, LaptopIcon, MonitorIcon, UsbIcon } from './voiceIcons';

function transportIcon(transport: string): ReactNode {
  if (transport === 'builtin') return <LaptopIcon size={16} />;
  if (transport === 'usb') return <UsbIcon size={16} />;
  if (transport === 'bluetooth') return <BluetoothIcon size={16} />;
  if (transport === 'hdmi') return <MonitorIcon size={16} />;
  if (transport === 'virtual') return <CableIcon size={16} />;
  return <MicIcon size={16} />;
}

export const LevelBar = memo(function LevelBar({ input, on }: { input: string; on: boolean }) {
  const ref = useRef<HTMLSpanElement>(null);
  useLevelDrive(ref, input, true);
  return (
    <span ref={ref} className="vs-lvl">
      <span className={on ? 'vs-lvl__fill is-on' : 'vs-lvl__fill'} />
    </span>
  );
});

const DeviceTile = memo(function DeviceTile({ device }: { device: VoiceMicItemUi }) {
  const t = useT();
  return (
    <div data-ui="voice-device" data-on={device.on ? 'true' : 'false'} className="vs-device">
      <div className="vs-device__top">
        <span className="vs-device__icon">{transportIcon(device.transport)}</span>
        <div style={{ minWidth: 0, flex: 1 }}>
          <p className="vs-device__name">{device.name}</p>
          <div className="vs-device__tags">
            {device.default && <VoicePill>{t('vsMicsDefault')}</VoicePill>}
            {device.bluetooth && (
              <VoicePill tone={device.on ? 'warn' : 'muted'}>{t('vsMicsBluetooth')}</VoicePill>
            )}
          </div>
        </div>
        {device.canToggle && (
          <Switch
            checked={device.on}
            label={device.name}
            onChange={() =>
              void rpc('ui.voice_toggle_mic_device', { id: device.id }).catch(() => {})
            }
          />
        )}
      </div>
      <LevelBar input={device.id} on={device.on} />
      {device.btWarning && (
        <p className="vs-device__bt">
          <TriangleAlertIcon size={12} />
          <span>{t('vsMicsBtWarning')}</span>
        </p>
      )}
    </div>
  );
});

export const MicrophonesCard = memo(function MicrophonesCard() {
  const t = useT();
  const visible = usePageVisible();
  const mics = useSlice('ui.voice_settings_mics', (m) => m);
  useVoiceMeter(!mics?.denied);

  useEffect(() => {
    if (!visible) return;
    void rpc('ui.voice_rescan_devices', { silent: true }).catch(() => {});
  }, [visible]);

  if (!mics) return null;

  const rescan = () => void rpc('ui.voice_rescan_devices', { silent: false }).catch(() => {});

  return (
    <SettingsCard
      title={t('vsMicsTitle')}
      icon={<MicIcon size={17} />}
      action={
        !mics.denied && mics.inputs.length > 0 ? (
          <SettingsButton
            tone="quiet"
            disabled={mics.rescanning}
            icon={<SyncIcon size={12} />}
            label={t('vsMicsRefresh')}
            onClick={rescan}
          />
        ) : undefined
      }
    >
      {mics.denied ? (
        <VoiceEmpty
          icon={<ShieldAlertIcon size={22} />}
          text={t('vxErrMicDenied')}
          action={
            mics.hasPrivacyUrl ? (
              <SettingsButton
                tone="accent"
                label={t('vxFixPrivacy')}
                onClick={() => void rpc('voice.mic_access').catch(() => {})}
              />
            ) : undefined
          }
        />
      ) : mics.inputs.length === 0 ? (
        <VoiceEmpty
          icon={<MicIcon size={22} />}
          text={t('vsMicsNone')}
          action={
            <SettingsButton
              disabled={mics.rescanning}
              icon={<SyncIcon size={12} />}
              label={t('vsMicsRefresh')}
              onClick={rescan}
            />
          }
        />
      ) : (
        <div>
          <SettingsSegmented<VoiceListenMode>
            value={mics.mode}
            full
            options={[
              { id: 'chosen', label: t('vsMicsModeChosen') },
              { id: 'where_i_speak', label: t('vsMicsModeWhereISpeak') },
              { id: 'everywhere', label: t('vsMicsModeEverywhere') },
            ]}
            onChange={(mode) => void rpc('voice.patch', { listen: { mode } }).catch(() => {})}
          />
          <div className="vs-mics-grid">
            {mics.inputs.map((device) => (
              <DeviceTile key={device.id} device={device} />
            ))}
          </div>
        </div>
      )}

      <div
        data-ui="settings-row"
        className="vs-block"
        style={{ marginTop: 14, borderTop: '1px solid var(--set-rule)', paddingBottom: 2 }}
      >
        <div className="vs-block__head">
          <span className="vs-block__icon">
            <AudioLinesIcon size={14} />
          </span>
          <span className="vs-block__text">
            <span className="vs-block__title">{t('vsMicsEcho')}</span>
          </span>
          <div style={{ width: 216 }}>
            <SettingsSegmented<VoiceEchoMode>
              value={mics.echo}
              full
              options={[
                { id: 'auto', label: t('vsMicsEchoAuto') },
                { id: 'on', label: t('vsMicsEchoOn') },
                { id: 'off', label: t('vsMicsEchoOff') },
              ]}
              onChange={(echo) => void rpc('voice.patch', { echo }).catch(() => {})}
            />
          </div>
        </div>
      </div>
    </SettingsCard>
  );
});
