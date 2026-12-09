import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { FxPatch, Range } from '../core/gen/rpc';
import { useT } from '../i18n';
import { Switch } from '../ui';
import { SoundSlider } from './SoundSlider';
import { sameFields } from './same';

const SPAN: Range = { min: 0, max: 1, step: 0.01 };

function patch(next: FxPatch) {
  void rpc('sound.set_fx', next).catch(() => {});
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
  const fx = useSlice('sound.effects', (s) => s);
  const ranges = useSlice('sound.catalog', (c) => c?.fxRanges);
  const texts = useSlice('ui.sound', (s) => s?.fx, sameFields);
  if (!fx) return null;
  const on = fx.enabled && !locked;

  return (
    <div data-ui="sound-effects-manual" className="sound-manual">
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
        label={t('sndFxEightD')}
        readout={t('sndHz', { value: texts?.eightDHz ?? '' })}
        value={fx.eightDHz}
        range={ranges?.eightDHz ?? SPAN}
        lit={on && fx.eightD}
        locked={locked}
        toggle={
          <Switch
            checked={fx.eightD}
            disabled={locked}
            label={t('sndFxEightD')}
            onChange={(eightD) => patch({ eightD })}
          />
        }
        onChange={(eightDHz) => patch({ eightDHz })}
      />
      <EffectSlider
        label={t('sndFxBass')}
        readout={t('sndDb', { value: texts?.bassDb ?? '' })}
        value={fx.bassDb}
        range={ranges?.bassDb ?? SPAN}
        lit={on && fx.bassDb > 0}
        locked={locked}
        onChange={(bassDb) => patch({ bassDb })}
      />
    </div>
  );
});
