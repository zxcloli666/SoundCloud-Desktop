import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type {
  VoiceDevice,
  VoiceEchoMode,
  VoiceLanguage,
  VoiceListenMode,
  VoicePatch,
  VoiceRelationRole,
} from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { openStar } from '../../star';
import { LockIcon, MicIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import { VoiceExtraCards } from './VoiceExtraCards';

const EMPTY_DEVICES: VoiceDevice[] = [];
const EMPTY_NOTES: string[] = [];

const ROLES: ReadonlyArray<VoiceRelationRole> = ['friend', 'assistant', 'butler', 'mentor', 'own'];

function patchVoice(patch: VoicePatch) {
  void rpc('voice.patch', patch).catch(() => {});
}

export const VoiceSection = memo(function VoiceSection() {
  const t = useT();
  const star = useSlice('voice.access', (a) => a?.star ?? true);
  const phase = useSlice('voice.state', (s) => s?.phase ?? 'off');
  const cfg = useSlice('voice.config', (c) => c);
  const inputs = useSlice('voice.devices', (d) => d?.inputs ?? EMPTY_DEVICES);
  const notes = useSlice('voice.notes', (n) => n ?? EMPTY_NOTES);

  if (!star) {
    return (
      <div data-ui="voice-locked">
        <SettingsCard
          title={t('stVoiceLocked')}
          icon={<LockIcon size={17} />}
          action={
            <SettingsButton
              tone="accent"
              label={t('stStarStatus')}
              onClick={() => openStar({ intent: 'buy' })}
            />
          }
        />
      </div>
    );
  }

  return (
    <>
      <div data-ui="voice-hero">
        <SettingsCard
          title={t('stVoiceTitle')}
          icon={<MicIcon size={17} />}
          action={
            <div className="set-inline-row">
              <SettingsChip>{phase}</SettingsChip>
              <Switch
                checked={cfg?.enabled ?? false}
                label={t('stVoiceEnable')}
                onChange={(enabled) => patchVoice({ enabled })}
              />
            </div>
          }
        >
          <SettingsRow title={t('stVoiceLang')}>
            <SettingsSegmented<VoiceLanguage>
              value={cfg?.language ?? 'ru'}
              options={[
                { id: 'ru', label: 'Русский' },
                { id: 'en', label: 'English' },
              ]}
              onChange={(language) => patchVoice({ language })}
            />
          </SettingsRow>
        </SettingsCard>
      </div>

      <SettingsCard title={t('stVoiceActivation')} icon={<MicIcon size={17} />}>
        <SettingsRow title={t('stVoiceWake')}>
          <Switch
            checked={cfg?.activation.wake.on ?? false}
            label={t('stVoiceWake')}
            onChange={(on) => patchVoice({ activation: { wake: { on } } })}
          />
        </SettingsRow>
        {cfg?.activation.wake.on && (
          <SettingsRow
            title="Wake sensitivity"
            value={`${Math.round((cfg.activation.wake.sensitivity ?? 0.5) * 100)}%`}
            stacked
          >
            <SettingsRange
              value={cfg.activation.wake.sensitivity ?? 0.5}
              min={0}
              max={1}
              step={0.05}
              onChange={(sensitivity) => patchVoice({ activation: { wake: { sensitivity } } })}
            />
          </SettingsRow>
        )}
        <SettingsRow title={t('stVoiceHeadset')}>
          <Switch
            checked={cfg?.activation.headset !== 'off'}
            label={t('stVoiceHeadset')}
            onChange={(on) => patchVoice({ activation: { headset: on ? 'double' : 'off' } })}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stVoiceMics')} icon={<MicIcon size={17} />}>
        <SettingsRow title={t('stVoiceMics')}>
          <SettingsSegmented<VoiceListenMode>
            value={cfg?.listen.mode ?? 'where_i_speak'}
            options={[
              { id: 'chosen', label: 'Chosen' },
              { id: 'where_i_speak', label: 'Auto' },
              { id: 'everywhere', label: 'All' },
            ]}
            onChange={(mode) => patchVoice({ listen: { mode } })}
          />
        </SettingsRow>
        {inputs.length > 0 && (
          <SettingsBlock>
            <div className="set-grid-2">
              {inputs.map((dev) => {
                const on = cfg?.listen.devices.includes(dev.id) ?? false;
                return (
                  <button
                    key={dev.id}
                    type="button"
                    data-ui="voice-device"
                    data-on={on ? 'true' : 'false'}
                    className="set-tile"
                    style={{ padding: '8px 10px' }}
                    data-active={on ? 'true' : 'false'}
                    onClick={() => {
                      const prev = cfg?.listen.devices ?? [];
                      const next = on ? prev.filter((id) => id !== dev.id) : [...prev, dev.id];
                      patchVoice({ listen: { devices: next } });
                    }}
                  >
                    <span className="set-truncate">{dev.name}</span>
                  </button>
                );
              })}
            </div>
          </SettingsBlock>
        )}
        <SettingsRow title={t('stVoiceEcho')}>
          <SettingsSegmented<VoiceEchoMode>
            value={cfg?.echo ?? 'auto'}
            options={[
              { id: 'auto', label: 'Auto' },
              { id: 'on', label: 'On' },
              { id: 'off', label: 'Off' },
            ]}
            onChange={(echo) => patchVoice({ echo })}
          />
        </SettingsRow>
      </SettingsCard>

      <SettingsCard title={t('stVoiceYou')} icon={<MicIcon size={17} />}>
        <SettingsRow
          title={t('stVoiceSpeed')}
          value={`${(cfg?.speak.speed ?? 1).toFixed(2)}×`}
          stacked
        >
          <SettingsRange
            value={cfg?.speak.speed ?? 1}
            min={0.8}
            max={1.3}
            step={0.05}
            onChange={(speed) => patchVoice({ speak: { speed } })}
          />
        </SettingsRow>
        <SettingsRow title={t('stVoicePitch')} value={`${cfg?.speak.pitch ?? 0}`} stacked>
          <SettingsRange
            value={cfg?.speak.pitch ?? 0}
            min={-4}
            max={4}
            step={1}
            onChange={(pitch) => patchVoice({ speak: { pitch } })}
          />
        </SettingsRow>
        <SettingsRow
          title={t('stVoiceDuck')}
          value={`${Math.round((cfg?.duck ?? 0.5) * 100)}%`}
          stacked
        >
          <SettingsRange
            value={cfg?.duck ?? 0.5}
            min={0}
            max={1}
            step={0.05}
            onChange={(duck) => patchVoice({ duck })}
          />
        </SettingsRow>
        <SettingsRow title={t('stVoiceReplies')}>
          <Switch
            checked={cfg?.speak.replies ?? true}
            label={t('stVoiceReplies')}
            onChange={(replies) => patchVoice({ speak: { replies } })}
          />
        </SettingsRow>
        <SettingsRow title={t('stVoiceLlm')}>
          <Switch
            checked={cfg?.llm ?? true}
            label={t('stVoiceLlm')}
            onChange={(llm) => patchVoice({ llm })}
          />
        </SettingsRow>
        <SettingsRow title={t('stVoiceRole')} stacked>
          <div className="set-inline-row">
            {ROLES.map((role) => {
              const on = cfg?.relation.role === role;
              return (
                <button
                  key={role}
                  type="button"
                  data-ui="voice-role"
                  data-on={on ? 'true' : 'false'}
                  className="sound-mini-btn"
                  data-active={on ? 'true' : 'false'}
                  onClick={() => patchVoice({ relation: { role } })}
                >
                  {role}
                </button>
              );
            })}
          </div>
        </SettingsRow>
        {notes.length > 0 && (
          <SettingsRow
            title={`Memory (${notes.length})`}
            value={
              <SettingsButton
                tone="quiet"
                label={t('stCacheClear')}
                onClick={() => void rpc('voice.notes_clear').catch(() => {})}
              />
            }
          />
        )}
      </SettingsCard>

      <VoiceExtraCards />
    </>
  );
});
