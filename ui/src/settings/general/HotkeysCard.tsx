import { memo, type ReactNode, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { HotkeyAction } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import {
  AlertCircleIcon,
  AudioLinesIcon,
  CheckIcon,
  CloseIcon,
  type HotkeyChordInput,
  HotkeyRecorder,
  KeyboardIcon,
  Switch,
  superKeyName,
} from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';
import { ACTION_LABEL_MAP, eventToAccelerator, HOTKEY_ACTIONS } from './hotkeysActions';

export { HotkeyCaps } from '../../ui';
export { eventToAccelerator };

const WAYLAND_COMMANDS = [
  'playerctl -p soundcloud_desktop play-pause',
  'playerctl -p soundcloud_desktop next',
  'playerctl -p soundcloud_desktop previous',
] as const;

const WaylandHotkeysHint = memo(function WaylandHotkeysHint() {
  const t = useT();
  const [copiedCmd, setCopiedCmd] = useState<string | null>(null);

  const copyCommand = (cmd: string) => {
    void navigator.clipboard
      ?.writeText(cmd)
      .then(() => {
        setCopiedCmd(cmd);
        window.setTimeout(() => setCopiedCmd((cur) => (cur === cmd ? null : cur)), 1600);
      })
      .catch(() => {});
  };

  return (
    <div className="set-notice">
      <span className="set-notice__icon">
        <AlertCircleIcon size={15} />
      </span>
      <div className="set-notice__body">
        <span className="set-notice__title">{t('hkWaylandTitle')}</span>
        <span>{t('hkWaylandDesc')}</span>
        {WAYLAND_COMMANDS.map((cmd) => {
          const isCopied = copiedCmd === cmd;
          return (
            <div key={cmd} className="set-cmd-row">
              <code>{cmd}</code>
              <SettingsButton
                tone="quiet"
                icon={isCopied ? <CheckIcon size={12} /> : undefined}
                label={isCopied ? t('stObsCopied') : t('hkWaylandCopy')}
                onClick={() => copyCommand(cmd)}
              />
            </div>
          );
        })}
      </div>
    </div>
  );
});

const HotkeysResetButton = memo(function HotkeysResetButton() {
  const t = useT();
  const isDefault = useSlice('hotkeys.status', (s) => s?.is_default ?? true);
  return (
    <SettingsButton
      tone="quiet"
      label={t('stHotkeysReset')}
      disabled={isDefault}
      onClick={() => void rpc('settings.desktop_reset_global_hotkeys').catch(() => {})}
    />
  );
});

const HotkeyRow = memo(function HotkeyRow({
  action,
  label,
  icon,
  enabled,
}: {
  action: HotkeyAction;
  label: string;
  icon: ReactNode;
  enabled: boolean;
}) {
  const t = useT();
  const value = useSlice('settings.desktop', (s) => s?.global_hotkeys[action] ?? '');
  const status = useSlice('hotkeys.status', (s) => s?.statuses[action]);
  const problem = useSlice('ui.settings_actions', (a) =>
    a?.hotkey_problem?.action === action ? a.hotkey_problem : null,
  );

  const clearProblem = useCallback(() => {
    void rpc('ui.settings_clear_hotkey_problem').catch(() => {});
  }, []);

  const onChord = useCallback(
    (chord: HotkeyChordInput) =>
      rpc('ui.settings_record_hotkey', { action, ...chord }).catch(() => false),
    [action],
  );

  const onChange = useCallback(
    (accelerator: string) => {
      void rpc('ui.settings_set_hotkey', { action, accelerator }).catch(() => {});
    },
    [action],
  );

  const problemText = problem
    ? problem.problem === 'needs_modifier'
      ? t('hkProblemNeedsModifier', { super: superKeyName() })
      : problem.problem === 'media_key'
        ? t('hkProblemMediaKey')
        : problem.problem === 'unsupported'
          ? t('hkProblemUnsupported')
          : problem.problem === 'reserved'
            ? t('hkProblemReserved')
            : problem.problem === 'duplicate' && problem.duplicate_action
              ? t('hkProblemDuplicate', { action: t(ACTION_LABEL_MAP[problem.duplicate_action]) })
              : t('hkProblemInvalid')
    : null;

  const active = enabled || status !== undefined;
  const statusFailure =
    active && value && status === 'taken'
      ? t('hkStatusTaken')
      : active && value && status === 'unsupported'
        ? t('hkStatusUnsupported')
        : null;

  return (
    <ProfileScope id={`hotkey-row-${action}`}>
      <div data-ui="settings-row" className={active ? 'set-hk-row' : 'set-hk-row set-row-dim'}>
        <div className="set-hk-row__lead">
          <span className="set-hk-row__icon">{icon}</span>
          <div className="set-hk-row__text">
            <span className="set-inline-row" style={{ gap: 6 }}>
              <span style={{ fontSize: 13.5, fontWeight: 500 }}>{label}</span>
              {active && value && status === 'registered' && (
                <span className="set-dot" data-tone="ok" title={t('hkStatusActive')} />
              )}
            </span>
            {problemText ? (
              <span className="set-hk-row__err">{problemText}</span>
            ) : statusFailure ? (
              <span className="set-hk-row__err" data-tone="bad">
                {statusFailure}
              </span>
            ) : null}
          </div>
        </div>

        <div className="set-inline-row" style={{ gap: 6 }}>
          <HotkeyRecorder
            value={value}
            excludeAction={action}
            ariaLabel={t('hkAssign', { action: label })}
            placeholder={t('stHotkeysUnset')}
            recordingLabel={t('hkRecordHint')}
            onChange={onChange}
            onChord={onChord}
            onStart={clearProblem}
            onCancel={clearProblem}
          />
          <button
            type="button"
            className="set-btn"
            data-tone="erase"
            disabled={!value}
            style={{ width: 32, padding: 0, opacity: value ? undefined : 0 }}
            aria-label={t('stHotkeysClear')}
            onClick={() => onChange('')}
          >
            <CloseIcon size={12} />
          </button>
        </div>
      </div>
    </ProfileScope>
  );
});

const HotkeysCardInner = memo(function HotkeysCardInner() {
  const t = useT();
  const enabled = useSlice('settings.desktop', (s) => s?.global_hotkeys_enabled ?? false);
  const disableLocal = useSlice('settings.desktop', (s) => s?.disable_local_hotkeys ?? false);
  const backend = useSlice('hotkeys.status', (s) => s?.backend ?? 'native');

  return (
    <SettingsCard
      title={t('stHotkeysTitle')}
      desc={t('stHotkeysDesc')}
      icon={<KeyboardIcon size={17} />}
      action={
        <Switch
          checked={enabled}
          label={t('stHotkeysTitle')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { global_hotkeys_enabled: next }).catch(() => {})
          }
        />
      }
    >
      {enabled && backend === 'wayland' && <WaylandHotkeysHint />}
      <SettingsRow title={t('kbEnableLocal')} desc={t('kbClickToRebind')}>
        <Switch
          checked={!disableLocal}
          label={t('kbEnableLocal')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { disable_local_hotkeys: !next }).catch(() => {})
          }
        />
      </SettingsRow>
      {HOTKEY_ACTIONS.map((item) => (
        <HotkeyRow
          key={item.id}
          action={item.id}
          label={t(item.labelKey)}
          icon={item.icon}
          enabled={enabled}
        />
      ))}
      <div className="set-hk-foot">
        <span className="set-inline-row set-muted" style={{ gap: 8, flex: 1, minWidth: 0 }}>
          <AudioLinesIcon size={14} />
          <span>{enabled ? t('hkMediaKeys') : t('hkOffHint')}</span>
        </span>
        <HotkeysResetButton />
      </div>
    </SettingsCard>
  );
});

export const HotkeysCard = memo(function HotkeysCard() {
  return (
    <ProfileScope id="hotkeys-card">
      <HotkeysCardInner />
    </ProfileScope>
  );
});
