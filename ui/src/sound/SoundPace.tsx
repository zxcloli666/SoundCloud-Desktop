import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { SoundKnob, SpeedPreset } from '../core/gen/rpc';
import { useT } from '../i18n';
import { GaugeIcon, MusicNoteIcon } from '../ui';
import { SoundSlider } from './SoundSlider';
import { sameFields, sameObjects } from './same';

const EMPTY_PRESETS: ReadonlyArray<SpeedPreset> = [];

const PaceRow = memo(function PaceRow({
  dataUi,
  icon,
  label,
  resetLabel,
  knob,
  onChange,
  onReset,
  children,
  footer,
}: {
  dataUi: string;
  icon: ReactNode;
  label: string;
  resetLabel: string;
  knob: SoundKnob;
  onChange: (value: number) => void;
  onReset: () => void;
  children?: ReactNode;
  footer?: ReactNode;
}) {
  return (
    <div data-ui={dataUi} className="sound-knob">
      <div className="sound-knob__head">
        <span className="sound-knob__icon" aria-hidden="true">
          {icon}
        </span>
        <span className="sound-label">{label}</span>
        {children}
        <button
          type="button"
          disabled={!knob.changed}
          title={knob.changed ? resetLabel : label}
          data-changed={knob.changed ? 'true' : undefined}
          className="sound-knob__reset"
          onClick={onReset}
        >
          {knob.text}
        </button>
      </div>
      <SoundSlider
        value={knob.value}
        min={knob.min}
        max={knob.max}
        step={knob.step}
        rest={knob.rest}
        lit={knob.changed}
        label={label}
        onChange={onChange}
        onDoubleClick={onReset}
      />
      {footer}
    </div>
  );
});

export const RateControl = memo(function RateControl() {
  const t = useT();
  const knob = useSlice('ui.sound', (s) => s?.rate, sameFields);
  const presets = useSlice('ui.sound', (s) => s?.speed_presets ?? EMPTY_PRESETS, sameObjects);
  if (!knob) return null;
  return (
    <PaceRow
      dataUi="sound-rate"
      icon={<GaugeIcon size={13} />}
      label={t('sndRate')}
      resetLabel={t('sndRateReset')}
      knob={knob}
      onChange={(rate) => void rpc('player.set_rate', { rate }).catch(() => {})}
      onReset={() => void rpc('player.reset_rate').catch(() => {})}
      footer={
        presets.length > 0 ? (
          <div data-ui="sound-rate-presets" className="sound-rate-presets">
            {presets.map((preset) => {
              const active = Math.abs(knob.value - preset.rate) < 0.005;
              const isRest = Math.abs(preset.rate - knob.rest) < 0.001;
              return (
                <button
                  key={preset.rate}
                  type="button"
                  aria-pressed={active}
                  className="sound-rate-chip"
                  onClick={() =>
                    void (
                      isRest
                        ? rpc('player.reset_rate')
                        : rpc('player.set_rate', { rate: preset.rate })
                    ).catch(() => {})
                  }
                >
                  {preset.text}
                </button>
              );
            })}
          </div>
        ) : undefined
      }
    />
  );
});

export const PitchControl = memo(function PitchControl() {
  const t = useT();
  const knob = useSlice('ui.sound', (s) => s?.pitch, sameFields);
  const auto = useSlice('ui.sound', (s) => s?.pitch_auto ?? true);
  if (!knob) return null;
  return (
    <PaceRow
      dataUi="sound-pitch"
      icon={<MusicNoteIcon size={13} />}
      label={t('sndPitch')}
      resetLabel={t('sndPitchReset')}
      knob={knob}
      onChange={(semitones) => void rpc('player.set_pitch', { semitones }).catch(() => {})}
      onReset={() => void rpc('player.reset_pitch').catch(() => {})}
    >
      <button
        type="button"
        aria-pressed={auto}
        title={t('sndPitchAuto')}
        className="sound-pill"
        onClick={() =>
          void rpc('player.set_pitch_mode', { mode: auto ? 'manual' : 'auto' }).catch(() => {})
        }
      >
        {t('sndEqAuto')}
      </button>
    </PaceRow>
  );
});
