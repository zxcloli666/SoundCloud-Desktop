import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceSpeakMode } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { MessageCircleIcon, MusicNoteIcon, SlidersIcon, Switch, VolumeIcon } from '../../ui';
import { SettingsCard, SettingsRange, SettingsSegmented } from '../primitives';
import { VoiceBlock } from './Block';
import { VoiceTile } from './VoiceTile';
import { CloudIcon, SpeakerIcon } from './voiceIcons';

function signed(n: number): string {
  if (n > 0) return `+${n}`;
  if (n < 0) return `−${Math.abs(n)}`;
  return '0';
}

function SliderBox({
  label,
  value,
  extra,
  children,
}: {
  label: string;
  value: string;
  extra?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="vs-slider">
      <div className="vs-slider__head">
        <span>{label}</span>
        <span className="vs-slider__val">{value}</span>
      </div>
      {children}
      {extra}
    </div>
  );
}

const DUCK_BARS = Array.from({ length: 28 }, (_, i) => ({
  wave: 0.45 + 0.55 * Math.abs(Math.sin(i * 0.9) * Math.cos(i * 0.37)),
  ducked: i >= 9 && i < 21,
}));

const DuckMeter = memo(function DuckMeter({ level }: { level: number }) {
  return (
    <span aria-hidden="true" className="vs-duck">
      {DUCK_BARS.map((bar, i) => (
        <span
          key={i}
          className={bar.ducked ? 'vs-duck__bar is-ducked' : 'vs-duck__bar'}
          style={{ transform: `scaleY(${Math.max(0.08, bar.wave * (bar.ducked ? level : 1))})` }}
        />
      ))}
    </span>
  );
});

export const VoicePickerCard = memo(function VoicePickerCard() {
  const t = useT();
  const data = useSlice('ui.voice_settings_voices', (v) => v);
  if (!data) return null;

  return (
    <SettingsCard title={t('vsVoiceTitle')} icon={<MessageCircleIcon size={17} />}>
      <div role="radiogroup" aria-label={t('vsVoiceTitle')} className="vs-voices-grid">
        {data.voices.map((tile) => (
          <VoiceTile
            key={tile.id}
            tile={tile}
            selected={data.selected === tile.id}
            onSelect={() => void rpc('voice.patch', { speak: { voice: tile.id } }).catch(() => {})}
          />
        ))}
      </div>

      <div style={{ marginTop: 14, borderTop: '1px solid var(--set-rule)' }}>
        {data.hasServer && (
          <VoiceBlock
            mark="settings-row"
            icon={<CloudIcon size={14} />}
            title={t('vsSpeakServer')}
            desc={t('vsSpeakServerDesc')}
            control={
              <Switch
                checked={data.server}
                label={t('vsSpeakServer')}
                onChange={(server) =>
                  void rpc('voice.patch', { speak: { server } }).catch(() => {})
                }
              />
            }
          />
        )}

        <VoiceBlock mark="settings-row" icon={<SlidersIcon size={14} />} title={t('vsVoiceSound')}>
          <div className="vs-sliders-row">
            <SliderBox label={t('vsVoiceSpeed')} value={`${data.speed.toFixed(2)}×`}>
              <SettingsRange
                value={data.speed}
                min={0.8}
                max={1.3}
                step={0.05}
                ariaLabel={t('vsVoiceSpeed')}
                onChange={(speed) => void rpc('voice.patch', { speak: { speed } }).catch(() => {})}
              />
            </SliderBox>
            <SliderBox label={t('vsVoicePitch')} value={signed(data.pitch)}>
              <SettingsRange
                value={data.pitch}
                min={-4}
                max={4}
                step={1}
                ariaLabel={t('vsVoicePitch')}
                onChange={(pitch) => void rpc('voice.patch', { speak: { pitch } }).catch(() => {})}
              />
            </SliderBox>
          </div>
        </VoiceBlock>

        <VoiceBlock
          mark="settings-row"
          icon={<SpeakerIcon size={14} />}
          title={t('vsVoiceSpeakOn')}
        >
          <SettingsSegmented<VoiceSpeakMode>
            value={data.speakMode}
            full
            options={[
              { id: 'with_music', label: t('vsVoiceSpeakWithMusic') },
              { id: 'device', label: t('vsVoiceSpeakDevice') },
              { id: 'where_i_listen', label: t('vsVoiceSpeakWhereIListen') },
            ]}
            onChange={(mode) => void rpc('ui.voice_set_speak_mode', { mode }).catch(() => {})}
          />
          {data.speakMode === 'device' && data.outputs.length > 0 && (
            <div className="vs-outputs">
              {data.outputs.map((out) => (
                <button
                  key={out.id}
                  type="button"
                  aria-pressed={out.selected}
                  data-look={out.selected ? 'on' : 'off'}
                  className="vs-choice-chip"
                  onClick={() =>
                    void rpc('voice.patch', { speak: { device: out.id } }).catch(() => {})
                  }
                >
                  {out.name}
                </button>
              ))}
            </div>
          )}
        </VoiceBlock>

        <VoiceBlock mark="settings-row" icon={<MusicNoteIcon size={14} />} title={t('vsVoiceDuck')}>
          <SliderBox
            label={t('vsVoiceDuckLabel')}
            value={`${Math.round(data.duck * 100)}%`}
            extra={<DuckMeter level={data.duck} />}
          >
            <SettingsRange
              value={data.duck}
              min={0}
              max={1}
              step={0.05}
              ariaLabel={t('vsVoiceDuck')}
              onChange={(duck) => void rpc('voice.patch', { duck }).catch(() => {})}
            />
          </SliderBox>
        </VoiceBlock>

        <VoiceBlock
          mark="settings-row"
          icon={<VolumeIcon size={14} />}
          title={t('vsVoiceReplies')}
          control={
            <Switch
              checked={data.replies}
              label={t('vsVoiceReplies')}
              onChange={(replies) =>
                void rpc('voice.patch', { speak: { replies } }).catch(() => {})
              }
            />
          }
        />
      </div>
    </SettingsCard>
  );
});
