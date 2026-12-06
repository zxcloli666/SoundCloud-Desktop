import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { HotkeyAction } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { CloseIcon, KeyboardIcon, Switch } from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';

const ACTIONS: ReadonlyArray<{ id: HotkeyAction; labelKey: MessageKey }> = [
  { id: 'playPause', labelKey: 'stHkPlayPause' },
  { id: 'next', labelKey: 'stHkNext' },
  { id: 'prev', labelKey: 'stHkPrev' },
  { id: 'volumeUp', labelKey: 'stHkVolUp' },
  { id: 'volumeDown', labelKey: 'stHkVolDown' },
  { id: 'mute', labelKey: 'stHkMute' },
  { id: 'like', labelKey: 'stHkLike' },
  { id: 'seekForward', labelKey: 'stHkSeekFwd' },
  { id: 'seekBack', labelKey: 'stHkSeekBack' },
];

const MOD_KEYS = new Set(['Control', 'Alt', 'Shift', 'Meta']);

export function eventToAccelerator(e: KeyboardEvent): string | null {
  if (MOD_KEYS.has(e.key)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push('Control');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  if (e.metaKey) parts.push('Super');
  const key =
    e.code === 'Space'
      ? 'Space'
      : e.key.startsWith('Arrow')
        ? e.key.replace('Arrow', '')
        : e.key.length === 1
          ? e.key.toUpperCase()
          : e.key;
  parts.push(key);
  return parts.join('+');
}

export function HotkeyCaps({ value }: { value: string }) {
  const parts = value.split('+').filter(Boolean);
  return (
    <span className="set-inline-row" style={{ gap: 4 }}>
      {parts.map((part) => (
        <kbd key={part} data-ui="kbd" className="set-kbd">
          {part}
        </kbd>
      ))}
    </span>
  );
}

const HotkeyRow = memo(function HotkeyRow({
  action,
  label,
}: {
  action: HotkeyAction;
  label: string;
}) {
  const t = useT();
  const value = useSlice('settings.desktop', (s) => s?.globalHotkeys[action] ?? '');
  const status = useSlice('hotkeys.status', (s) => s?.statuses[action]);
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;
    void rpc('hotkeys.set_suspended', { suspended: true }).catch(() => {});
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        setRecording(false);
        return;
      }
      if (e.key === 'Backspace' || e.key === 'Delete') {
        void rpc('settings.desktop_set_global_hotkey', { action, accelerator: '' }).catch(() => {});
        setRecording(false);
        return;
      }
      const acc = eventToAccelerator(e);
      if (!acc) return;
      void rpc('settings.desktop_set_global_hotkey', { action, accelerator: acc }).catch(() => {});
      setRecording(false);
    };
    window.addEventListener('keydown', onKey, true);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      void rpc('hotkeys.set_suspended', { suspended: false }).catch(() => {});
    };
  }, [recording, action]);

  const tone = status === 'registered' ? 'ok' : status === 'taken' ? 'bad' : undefined;

  return (
    <SettingsRow
      title={
        <span className="set-inline-row">
          <span>{label}</span>
          {value && tone && <span className="set-dot" data-tone={tone} title={status} />}
        </span>
      }
    >
      <div className="set-inline-row">
        <button
          type="button"
          className="set-btn"
          data-tone={recording ? 'accent' : undefined}
          onClick={() => setRecording((v) => !v)}
        >
          {recording ? (
            t('stHotkeysPress')
          ) : value ? (
            <HotkeyCaps value={value} />
          ) : (
            t('stHotkeysUnset')
          )}
        </button>
        {value && (
          <button
            type="button"
            className="set-btn"
            data-tone="erase"
            aria-label={t('stHotkeysClear')}
            onClick={() =>
              void rpc('settings.desktop_set_global_hotkey', { action, accelerator: '' }).catch(
                () => {},
              )
            }
          >
            <CloseIcon size={12} />
          </button>
        )}
      </div>
    </SettingsRow>
  );
});

export const HotkeysCard = memo(function HotkeysCard() {
  const t = useT();
  const enabled = useSlice('settings.desktop', (s) => s?.globalHotkeysEnabled ?? false);
  const backend = useSlice('hotkeys.status', (s) => s?.backend ?? 'native');

  return (
    <SettingsCard
      title={t('stHotkeysTitle')}
      desc={t('stHotkeysDesc')}
      icon={<KeyboardIcon size={17} />}
      action={
        <div className="set-inline-row">
          <SettingsButton
            tone="quiet"
            label={t('stHotkeysReset')}
            onClick={() => void rpc('settings.desktop_reset_global_hotkeys').catch(() => {})}
          />
          <Switch
            checked={enabled}
            label={t('stHotkeysTitle')}
            onChange={(next) =>
              void rpc('settings.desktop_patch', { globalHotkeysEnabled: next }).catch(() => {})
            }
          />
        </div>
      }
    >
      {backend === 'wayland' && (
        <div className="set-row">
          <span className="set-muted">Wayland GlobalShortcuts portal</span>
        </div>
      )}
      {ACTIONS.map((item) => (
        <HotkeyRow key={item.id} action={item.id} label={t(item.labelKey)} />
      ))}
    </SettingsCard>
  );
});
