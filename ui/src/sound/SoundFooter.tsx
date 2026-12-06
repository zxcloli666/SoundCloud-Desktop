import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { formatCountdown, formatTime, Slider } from '../ui';

const SLEEP_MINS = [15, 30, 45, 60] as const;

const RateControl = memo(function RateControl() {
  const t = useT();
  const rate = useSlice('player.now', (s) => s?.rate ?? 1);
  return (
    <div data-ui="sound-rate" className="sound-foot-box">
      <div className="sound-foot-box__head">
        <span>{t('sndRate')}</span>
        <button
          type="button"
          className="sound-mini-btn"
          onClick={() => void rpc('player.reset_rate').catch(() => {})}
        >
          {rate.toFixed(2)}×
        </button>
      </div>
      <Slider
        value={rate}
        min={0.5}
        max={2}
        step={0.05}
        snapPoints={[1]}
        ariaLabel={t('sndRate')}
        onChange={(v) => void rpc('player.set_rate', { rate: v }).catch(() => {})}
        onDoubleClick={() => void rpc('player.reset_rate').catch(() => {})}
      />
    </div>
  );
});

const PitchControl = memo(function PitchControl() {
  const t = useT();
  const pitch = useSlice('player.now', (s) => s?.pitch ?? 0);
  const mode = useSlice('player.now', (s) => s?.pitchMode ?? 'auto');
  return (
    <div data-ui="sound-pitch" className="sound-foot-box">
      <div className="sound-foot-box__head">
        <span>{t('sndPitch')}</span>
        <div className="set-inline-row">
          <button
            type="button"
            className="sound-mini-btn"
            data-active={mode === 'manual' ? 'true' : 'false'}
            title={mode === 'auto' ? t('sndPitchAuto') : t('sndPitchManual')}
            onClick={() =>
              void rpc('player.set_pitch_mode', {
                mode: mode === 'auto' ? 'manual' : 'auto',
              }).catch(() => {})
            }
          >
            {mode === 'auto' ? t('sndEqAuto') : 'Manual'}
          </button>
          <button
            type="button"
            className="sound-mini-btn"
            onClick={() => void rpc('player.reset_pitch').catch(() => {})}
          >
            {pitch > 0 ? `+${pitch.toFixed(1)}` : pitch.toFixed(1)} st
          </button>
        </div>
      </div>
      <Slider
        value={pitch}
        min={-12}
        max={12}
        step={0.5}
        snapPoints={[0]}
        ariaLabel={t('sndPitch')}
        onChange={(v) => void rpc('player.set_pitch', { semitones: v }).catch(() => {})}
        onDoubleClick={() => void rpc('player.reset_pitch').catch(() => {})}
      />
    </div>
  );
});

const SleepControl = memo(function SleepControl() {
  const t = useT();
  const kind = useSlice('player.sleep', (s) => s?.kind ?? null);
  const endsAt = useSlice('player.sleep', (s) => s?.endsAt ?? null);
  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));

  useEffect(() => {
    if (!endsAt) return;
    const tick = () => {
      if (document.visibilityState !== 'hidden') setNowSec(Math.floor(Date.now() / 1000));
    };
    tick();
    const id = setInterval(tick, 1000);
    return () => clearInterval(id);
  }, [endsAt]);

  const leftSec = endsAt ? Math.max(0, Math.round(endsAt / 1000 - nowSec)) : 0;

  return (
    <div data-ui="sound-sleep" className="sound-foot-box">
      <div className="sound-foot-box__head">
        <span>{t('sndSleep')}</span>
        {kind && (
          <button
            type="button"
            className="sound-mini-btn"
            data-active="true"
            onClick={() => void rpc('sleep.cancel').catch(() => {})}
          >
            {kind === 'track' ? t('sndSleepEnd') : formatCountdown(leftSec)} · {t('sndSleepCancel')}
          </button>
        )}
      </div>
      <div className="sound-foot-pills">
        {SLEEP_MINS.map((m) => (
          <button
            key={m}
            type="button"
            className="sound-mini-btn"
            onClick={() => void rpc('sleep.start', { minutes: m }).catch(() => {})}
          >
            {m}m
          </button>
        ))}
        <button
          type="button"
          className="sound-mini-btn"
          data-active={kind === 'track' ? 'true' : 'false'}
          onClick={() => void rpc('sleep.at_track_end').catch(() => {})}
        >
          {t('sndSleepEnd')}
        </button>
      </div>
    </div>
  );
});

const LoopControl = memo(function LoopControl() {
  const t = useT();
  const loop = useSlice('player.now', (s) => s?.abLoop ?? null);
  return (
    <div data-ui="sound-loop" className="sound-foot-box">
      <div className="sound-foot-box__head">
        <span>{t('sndLoop')}</span>
        {loop && (
          <span className="set-muted">
            {formatTime(loop.a)}
            {loop.b !== null && loop.b !== undefined ? ` – ${formatTime(loop.b)}` : ' – …'}
          </span>
        )}
      </div>
      <div className="sound-foot-pills">
        <button
          type="button"
          className="sound-mini-btn"
          data-active={loop ? 'true' : 'false'}
          onClick={() => void rpc('player.ab_cycle', {}).catch(() => {})}
        >
          {!loop ? 'A' : loop.b === null ? 'B' : 'A–B'}
        </button>
        {loop && (
          <button
            type="button"
            className="sound-mini-btn"
            onClick={() => void rpc('player.ab_clear').catch(() => {})}
          >
            {t('sndLoopClear')}
          </button>
        )}
      </div>
    </div>
  );
});

export const SoundFooter = memo(function SoundFooter() {
  return (
    <div className="sound-foot">
      <RateControl />
      <PitchControl />
      <SleepControl />
      <LoopControl />
    </div>
  );
});
