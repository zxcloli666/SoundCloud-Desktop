import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import type { HotkeyAction } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  CloseIcon,
  type HotkeyChordInput,
  HotkeyRecorder,
  KeyboardIcon,
  MessageCircleIcon,
  Switch,
  superKeyName,
} from '../../ui';
import { VxEar, VxWand } from '../../voice/icons';
import { SettingsButton, SettingsCard, SettingsSegmented } from '../primitives';
import { VoiceBlock } from './Block';
import { HeadsetTester, WakeBlock } from './HeadsetAndWake';
import { HandIcon, HeadsetIcon } from './voiceIcons';

const ACTION_LABEL_MAP: Record<HotkeyAction, MessageKey> = {
  play_pause: 'stHkPlayPause',
  next: 'stHkNext',
  prev: 'stHkPrev',
  volume_up: 'stHkVolUp',
  volume_down: 'stHkVolDown',
  mute: 'stHkMute',
  like: 'stHkLike',
  seek_forward: 'stHkSeekFwd',
  seek_back: 'stHkSeekBack',
  mini_player_toggle: 'stHkMiniToggle',
  mini_player_mode: 'stHkMiniMode',
  mini_player_click_through: 'stHkMiniClickThrough',
};

export const ActivationCard = memo(function ActivationCard() {
  const t = useT();
  const act = useSlice('ui.voice_settings_activation', (a) => a);

  const clearProblem = useCallback(() => {
    void rpc('ui.voice_clear_hotkey_problem').catch(() => {});
  }, []);

  const onChord = useCallback(
    (chord: HotkeyChordInput) => rpc('ui.voice_record_hotkey', chord).catch(() => false),
    [],
  );

  const onClearHotkey = useCallback(() => {
    void rpc('ui.voice_clear_hotkey').catch(() => {});
  }, []);

  if (!act) return null;

  const problemText = act.hotkey_problem
    ? act.hotkey_problem.problem === 'needs_modifier'
      ? t('hkProblemNeedsModifier', { super: superKeyName() })
      : act.hotkey_problem.problem === 'media_key'
        ? t('hkProblemMediaKey')
        : act.hotkey_problem.problem === 'unsupported'
          ? t('hkProblemUnsupported')
          : act.hotkey_problem.problem === 'reserved'
            ? t('hkProblemReserved')
            : act.hotkey_problem.problem === 'duplicate' && act.hotkey_problem.duplicate_action
              ? t('hkProblemDuplicate', {
                  action: t(ACTION_LABEL_MAP[act.hotkey_problem.duplicate_action]),
                })
              : t('hkProblemInvalid')
    : null;

  const statusErr =
    act.hotkey && act.hotkey_status?.status === 'taken'
      ? t('hkStatusTaken')
      : act.hotkey && act.hotkey_status?.status === 'unsupported'
        ? t('hkStatusUnsupported')
        : null;

  const secLabel = (seconds: number) =>
    seconds === 0 ? t('vsActFollowOff') : t('vsActSeconds', { count: seconds });

  const followAfterSelected =
    act.follow_after_options.find((o) => o.selected)?.seconds ?? act.follow_after;
  const followTalkSelected =
    act.follow_talk_options.find((o) => o.selected)?.seconds ?? act.follow_talk;

  return (
    <SettingsCard title={t('vsActTitle')} icon={<HandIcon size={17} />}>
      <VoiceBlock
        mark="settings-row"
        icon={<KeyboardIcon size={14} />}
        title={t('vsActHotkey')}
        control={
          <>
            <HotkeyRecorder
              value={act.hotkey ?? ''}
              ariaLabel={t('vsActHotkey')}
              placeholder={t('stHotkeysUnset')}
              recordingLabel={t('hkRecordHint')}
              onChange={(accelerator) => {
                if (!accelerator) onClearHotkey();
              }}
              onChord={onChord}
              onStart={clearProblem}
              onCancel={clearProblem}
            />
            <button
              type="button"
              className="set-btn"
              data-tone="erase"
              disabled={!act.hotkey}
              style={{ width: 32, padding: 0, opacity: act.hotkey ? undefined : 0 }}
              aria-label={t('stHotkeysClear')}
              onClick={onClearHotkey}
            >
              <CloseIcon size={12} />
            </button>
          </>
        }
      >
        {problemText && <p className="set-hk-row__err">{problemText}</p>}
        {!problemText && statusErr && (
          <p className="set-hk-row__err" data-tone="bad">
            {statusErr}
          </p>
        )}
        <div style={{ maxWidth: 340, marginTop: problemText || statusErr ? 8 : 0 }}>
          <SettingsSegmented<'hold' | 'tap'>
            value={act.hold ? 'hold' : 'tap'}
            options={[
              { id: 'hold', label: t('vsActHold') },
              { id: 'tap', label: t('vsActTap') },
            ]}
            onChange={(mode) =>
              void rpc('voice.patch', { activation: { hold: mode === 'hold' } }).catch(() => {})
            }
          />
        </div>
      </VoiceBlock>

      <VoiceBlock
        mark="settings-row"
        icon={<HeadsetIcon size={14} />}
        title={t('vsActHeadset')}
        control={
          <Switch
            checked={act.headset_on}
            label={t('vsActHeadset')}
            onChange={(on) => void rpc('ui.voice_set_headset_enabled', { on }).catch(() => {})}
          />
        }
      >
        {act.headset_on && <HeadsetTester act={act} />}
      </VoiceBlock>

      <VoiceBlock
        mark="settings-row"
        icon={<VxWand size={14} />}
        title={t('vsActWake')}
        control={
          <Switch
            checked={act.wake_supported && act.wake_on}
            disabled={!act.wake_supported}
            label={t('vsActWake')}
            onChange={(on) =>
              void rpc('voice.patch', { activation: { wake: { on } } }).catch(() => {})
            }
          />
        }
      >
        {!act.wake_supported ? (
          <div className="vs-wake-unavail">
            <span>{t('vsActWakeServerNote')}</span>
            <SettingsButton
              label={t('vsActSwitchHybrid')}
              onClick={() => void rpc('ui.voice_set_mode', { mode: 'hybrid' }).catch(() => {})}
            />
          </div>
        ) : (
          act.wake_on && <WakeBlock act={act} />
        )}
      </VoiceBlock>

      <VoiceBlock
        mark="settings-row"
        icon={<VxEar size={14} />}
        title={t('vsActFollow')}
        control={
          <SettingsSegmented<string>
            value={String(followAfterSelected)}
            options={act.follow_after_options.map((o) => ({
              id: String(o.seconds),
              label: secLabel(o.seconds),
            }))}
            onChange={(val) =>
              void rpc('voice.patch', { follow: { after: Number(val) } }).catch(() => {})
            }
          />
        }
      />

      <VoiceBlock
        mark="settings-row"
        icon={<MessageCircleIcon size={14} />}
        title={t('vsActTalk')}
        desc={t('vsActTalkHow')}
        control={
          <SettingsSegmented<string>
            value={String(followTalkSelected)}
            options={act.follow_talk_options.map((o) => ({
              id: String(o.seconds),
              label: secLabel(o.seconds),
            }))}
            onChange={(val) =>
              void rpc('voice.patch', { follow: { talk: Number(val) } }).catch(() => {})
            }
          />
        }
      />
    </SettingsCard>
  );
});
