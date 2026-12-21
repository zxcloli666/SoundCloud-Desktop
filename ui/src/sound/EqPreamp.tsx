import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { SoundSlider } from './SoundSlider';

function setPreamp(preamp: number | null) {
  void rpc('sound.set_eq_preamp', { preamp }).catch(() => {});
}

export const EqPreamp = memo(function EqPreamp() {
  const t = useT();
  const on = useSlice('sound.eq', (s) => s?.enabled ?? false);
  const preamp = useSlice('sound.eq', (s) => s?.preamp ?? null);
  const safe = useSlice('sound.eq', (s) => s?.auto_preamp ?? 0);
  const clipping = useSlice('sound.eq', (s) => s?.clipping ?? false);
  const range = useSlice('sound.catalog', (c) => c?.eq.preamp);
  const text = useSlice('ui.sound', (s) => s?.preamp ?? '');
  const auto = preamp === null;

  return (
    <div
      data-ui="sound-preamp"
      data-clipping={clipping ? 'true' : undefined}
      data-on={on ? 'true' : undefined}
      className="sound-preamp"
    >
      <button
        type="button"
        aria-pressed={auto}
        title={t('sndEqPreampAuto')}
        className="sound-pill"
        data-warn={clipping ? 'true' : undefined}
        onClick={() => setPreamp(null)}
      >
        {t('sndEqAuto')}
      </button>
      <SoundSlider
        vertical
        value={preamp ?? safe}
        min={range?.min ?? -24}
        max={range?.max ?? 6}
        step={range?.step ?? 0.5}
        rest={0}
        safe={safe}
        lit={!auto}
        hollow={auto}
        label={t('sndEqPreamp')}
        onChange={setPreamp}
        onDoubleClick={() => setPreamp(null)}
      />
      <span className="sound-preamp__read">
        <span className="sound-preamp__gain">{text}</span>
        <span className="sound-preamp__name">{t('sndEqPreamp')}</span>
      </span>
    </div>
  );
});
