import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { FxPatch, Range, ReverbPreset, ReverbSpace } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { Switch } from '../ui';
import { SoundSlider } from './SoundSlider';
import { sameFields, sameObjects } from './same';

const SPAN: Range = { min: 0, max: 1, step: 0.01 };
const EMPTY_REVERB: ReadonlyArray<ReverbPreset> = [];
const SPACE_LABELS: Record<ReverbSpace, MessageKey> = {
  room: 'sndRevRoom',
  hall: 'sndRevHall',
  air: 'sndRevAir',
};

function patch(next: FxPatch) {
  void rpc('sound.set_fx', next).catch(() => {});
}

function near(a: number, b: number): boolean {
  return Math.abs(a - b) < 0.015;
}

const EffectSlider = memo(function EffectSlider({
  label,
  readout,
  value,
  range,
  lit,
  locked,
  toggle,
  onChange,
}: {
  label: string;
  readout: string;
  value: number;
  range: Range;
  lit: boolean;
  locked: boolean;
  toggle?: ReactNode;
  onChange: (value: number) => void;
}) {
  return (
    <div className="sound-knob" data-locked={locked ? 'true' : undefined}>
      <div className="sound-knob__head">
        <span className="sound-label">{label}</span>
        <span className="sound-knob__read">{readout}</span>
        {toggle}
      </div>
      <SoundSlider
        value={value}
        min={range.min}
        max={range.max}
        step={range.step}
        lit={lit}
        disabled={locked}
        label={label}
        onChange={onChange}
      />
    </div>
  );
});

export const EffectsManual = memo(function EffectsManual({ locked }: { locked: boolean }) {
  const t = useT();
  const fx = useSlice('sound.effects', (s) => s, sameFields);
  const ranges = useSlice('sound.catalog', (c) => c?.fx_ranges);
  const spaces = useSlice('sound.catalog', (c) => c?.reverb_presets ?? EMPTY_REVERB, sameObjects);
  const texts = useSlice('ui.sound', (s) => s?.fx, sameFields);
  if (!fx) return null;
  const on = fx.enabled && !locked;

  return (
    <div data-ui="sound-effects-manual" className="sound-manual">
      {spaces.length > 0 && (
        <div
          data-ui="sound-reverb-presets"
          data-locked={locked ? 'true' : undefined}
          className="sound-reverb-bar"
        >
          {spaces.map((space) => {
            const active =
              on &&
              near(fx.reverb, space.reverb) &&
              near(fx.room, space.room) &&
              near(fx.warmth, space.warmth);
            return (
              <button
                key={space.id}
                type="button"
                disabled={locked}
                aria-pressed={active}
                className={`ui-chip snd-chip snd-chip--space${active ? ' is-active' : ''}`}
                onClick={() =>
                  patch({ reverb: space.reverb, room: space.room, warmth: space.warmth })
                }
              >
                {t(SPACE_LABELS[space.id])}
              </button>
            );
          })}
        </div>
      )}
      <div className="sound-manual__reverb">
        <EffectSlider
          label={t('sndFxReverb')}
          readout={texts?.reverb ?? ''}
          value={fx.reverb}
          range={ranges?.reverb ?? SPAN}
          lit={on && fx.reverb > 0}
          locked={locked}
          onChange={(reverb) => patch({ reverb })}
        />
        <EffectSlider
          label={t('sndFxRoom')}
          readout={texts?.room ?? ''}
          value={fx.room}
          range={ranges?.room ?? SPAN}
          lit={on && fx.reverb > 0}
          locked={locked}
          onChange={(room) => patch({ room })}
        />
        <EffectSlider
          label={t('sndFxWarmth')}
          readout={texts?.warmth ?? ''}
          value={fx.warmth}
          range={ranges?.warmth ?? SPAN}
          lit={on && fx.reverb > 0}
          locked={locked}
          onChange={(warmth) => patch({ warmth })}
        />
      </div>
      <div className="sound-manual__extra">
        <EffectSlider
          label={t('sndFxEightD')}
          readout={t('sndHz', { value: texts?.eight_d_hz ?? '' })}
          value={fx.eight_d_hz}
          range={ranges?.eight_d_hz ?? SPAN}
          lit={on && fx.eight_d}
          locked={locked}
          toggle={
            <Switch
              checked={fx.eight_d}
              disabled={locked}
              label={t('sndFxEightD')}
              onChange={(eightD) => patch({ eight_d: eightD })}
            />
          }
          onChange={(eightDHz) => patch({ eight_d_hz: eightDHz })}
        />
        <EffectSlider
          label={t('sndFxBass')}
          readout={t('sndDb', { value: texts?.bass_db ?? '' })}
          value={fx.bass_db}
          range={ranges?.bass_db ?? SPAN}
          lit={on && fx.bass_db > 0}
          locked={locked}
          onChange={(bassDb) => patch({ bass_db: bassDb })}
        />
      </div>
    </div>
  );
});
