import { memo, type ReactNode, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { HotkeyAction } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { type MessageKey, useT } from '../../i18n';
import {
  AlertCircleIcon,
  AudioLinesIcon,
  CheckIcon,
  CloseIcon,
  HeartIcon,
  type HotkeyChordInput,
  HotkeyRecorder,
  KeyboardIcon,
  NextIcon,
  PlayIcon,
  PrevIcon,
  Switch,
  superKeyName,
  VolumeIcon,
} from '../../ui';
import { SettingsButton, SettingsCard } from '../primitives';

export { HotkeyCaps } from '../../ui';

const MOD_CODES = new Set([
  'ControlLeft',
  'ControlRight',
  'AltLeft',
  'AltRight',
  'ShiftLeft',
  'ShiftRight',
  'MetaLeft',
  'MetaRight',
  'OSLeft',
  'OSRight',
]);

export function eventToAccelerator(e: KeyboardEvent): string | null {
  if (!e.code || MOD_CODES.has(e.code)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push('Control');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  if (e.metaKey) parts.push('Super');
  parts.push(e.code);
  return parts.join('+');
}

const ACTIONS: ReadonlyArray<{
  id: HotkeyAction;
  labelKey: MessageKey;
  icon: ReactNode;
}> = [
  { id: 'playPause', labelKey: 'stHkPlayPause', icon: <PlayIcon size={13} /> },
  { id: 'next', labelKey: 'stHkNext', icon: <NextIcon size={13} /> },
  { id: 'prev', labelKey: 'stHkPrev', icon: <PrevIcon size={13} /> },
  { id: 'volumeUp', labelKey: 'stHkVolUp', icon: <VolumeIcon size={13} level={80} /> },
  { id: 'volumeDown', labelKey: 'stHkVolDown', icon: <VolumeIcon size={13} level={25} /> },
  { id: 'mute', labelKey: 'stHkMute', icon: <VolumeIcon size={13} level={0} /> },
  { id: 'like', labelKey: 'stHkLike', icon: <HeartIcon size={13} /> },
  { id: 'seekForward', labelKey: 'stHkSeekFwd', icon: <NextIcon size={13} /> },
  { id: 'seekBack', labelKey: 'stHkSeekBack', icon: <PrevIcon size={13} /> },
];

const ACTION_LABEL_MAP: Record<HotkeyAction, MessageKey> = {
  playPause: 'stHkPlayPause',
  next: 'stHkNext',
  prev: 'stHkPrev',
  volumeUp: 'stHkVolUp',
  volumeDown: 'stHkVolDown',
  mute: 'stHkMute',
  like: 'stHkLike',
  seekForward: 'stHkSeekFwd',
  seekBack: 'stHkSeekBack',
};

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
  const isDefault = useSlice('hotkeys.status', (s) => s?.isDefault ?? true);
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
  const value = useSlice('settings.desktop', (s) => s?.globalHotkeys[action] ?? '');
  const status = useSlice('hotkeys.status', (s) => s?.statuses[action]);
  const problem = useSlice('ui.settings_actions', (a) =>
    a?.hotkeyProblem?.action === action ? a.hotkeyProblem : null,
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
    ? problem.problem === 'needsModifier'
      ? t('hkProblemNeedsModifier', { super: superKeyName() })
      : problem.problem === 'mediaKey'
        ? t('hkProblemMediaKey')
        : problem.problem === 'unsupported'
          ? t('hkProblemUnsupported')
          : problem.problem === 'reserved'
            ? t('hkProblemReserved')
            : problem.problem === 'duplicate' && problem.duplicateAction
              ? t('hkProblemDuplicate', { action: t(ACTION_LABEL_MAP[problem.duplicateAction]) })
              : t('hkProblemInvalid')
    : null;

  const statusFailure =
    enabled && value && status === 'taken'
      ? t('hkStatusTaken')
      : enabled && value && status === 'unsupported'
        ? t('hkStatusUnsupported')
        : null;

  return (
    <ProfileScope id={`hotkey-row-${action}`}>
      <div className={enabled ? 'set-hk-row' : 'set-hk-row set-row-dim'}>
        <div className="set-hk-row__lead">
          <span className="set-hk-row__icon">{icon}</span>
          <div className="set-hk-row__text">
            <span className="set-inline-row" style={{ gap: 6 }}>
              <span style={{ fontSize: 13.5, fontWeight: 500 }}>{label}</span>
              {enabled && value && status === 'registered' && (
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
  const enabled = useSlice('settings.desktop', (s) => s?.globalHotkeysEnabled ?? false);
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
            void rpc('settings.desktop_patch', { globalHotkeysEnabled: next }).catch(() => {})
          }
        />
      }
    >
      {enabled && backend === 'wayland' && <WaylandHotkeysHint />}
      {ACTIONS.map((item) => (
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
