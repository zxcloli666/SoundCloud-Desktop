import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { EffectPreset } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openStar } from '../star';
import { Button, ExpandIcon, LockIcon, MinimizeIcon, Switch } from '../ui';

const PRESETS: ReadonlyArray<{ id: EffectPreset; labelKey: MessageKey }> = [
  { id: 'off', labelKey: 'sndFxOff' },
  { id: 'slowedReverb', labelKey: 'sndFxSlowedReverb' },
  { id: 'spedUp', labelKey: 'sndFxSpedUp' },
  { id: 'eightD', labelKey: 'sndFxEightDPreset' },
  { id: 'bass', labelKey: 'sndFxBassPreset' },
  { id: 'custom', labelKey: 'sndFxCustom' },
];

const ManualEffects = memo(function ManualEffects() {
  const t = useT();
  const reverb = useSlice('sound.effects', (s) => s?.reverb ?? 0);
  const room = useSlice('sound.effects', (s) => s?.room ?? 0);
  const eightD = useSlice('sound.effects', (s) => s?.eightD ?? false);
  const eightDHz = useSlice('sound.effects', (s) => s?.eightDHz ?? 0.15);
  const bassDb = useSlice('sound.effects', (s) => s?.bassDb ?? 0);
  const ranges = useSlice('sound.catalog', (c) => c?.fxRanges);

  const patch = (next: {
    reverb?: number;
    room?: number;
    eightD?: boolean;
    eightDHz?: number;
    bassDb?: number;
  }) => {
    void rpc('sound.set_fx', next).catch(() => {});
  };

  return (
    <div data-ui="sound-effects-manual" className="sound-manual">
      <div className="sound-manual-cell">
        <div className="sound-manual-cell__head">
          <span>{t('sndFxReverb')}</span>
          <span>{Math.round(reverb * 100)}%</span>
        </div>
        <input
          type="range"
          min={ranges?.reverb.min ?? 0}
          max={ranges?.reverb.max ?? 1}
          step={ranges?.reverb.step ?? 0.01}
          value={reverb}
          aria-label={t('sndFxReverb')}
          className="set-range"
          onChange={(e) => patch({ reverb: Number(e.target.value) })}
        />
      </div>

      <div className="sound-manual-cell">
        <div className="sound-manual-cell__head">
          <span>{t('sndFxRoom')}</span>
          <span>{Math.round(room * 100)}%</span>
        </div>
        <input
          type="range"
          min={ranges?.room.min ?? 0}
          max={ranges?.room.max ?? 1}
          step={ranges?.room.step ?? 0.01}
          value={room}
          aria-label={t('sndFxRoom')}
          className="set-range"
          onChange={(e) => patch({ room: Number(e.target.value) })}
        />
      </div>

      <div className="sound-manual-cell">
        <div className="sound-manual-cell__head">
          <span>{t('sndFxEightD')}</span>
          <Switch
            checked={eightD}
            onChange={(on) => patch({ eightD: on })}
            label={t('sndFxEightD')}
          />
        </div>
        <input
          type="range"
          min={ranges?.eightDHz.min ?? 0.05}
          max={ranges?.eightDHz.max ?? 0.5}
          step={ranges?.eightDHz.step ?? 0.01}
          value={eightDHz}
          disabled={!eightD}
          aria-label={t('sndFxEightD')}
          className="set-range"
          onChange={(e) => patch({ eightDHz: Number(e.target.value) })}
        />
      </div>

      <div className="sound-manual-cell">
        <div className="sound-manual-cell__head">
          <span>{t('sndFxBass')}</span>
          <span>+{bassDb.toFixed(1)} dB</span>
        </div>
        <input
          type="range"
          min={ranges?.bassDb.min ?? 0}
          max={ranges?.bassDb.max ?? 12}
          step={ranges?.bassDb.step ?? 0.5}
          value={bassDb}
          aria-label={t('sndFxBass')}
          className="set-range"
          onChange={(e) => patch({ bassDb: Number(e.target.value) })}
        />
      </div>
    </div>
  );
});

export const EffectsSection = memo(function EffectsSection({
  full,
  onToggleExpand,
}: {
  full: boolean;
  onToggleExpand: () => void;
}) {
  const t = useT();
  const enabled = useSlice('sound.effects', (s) => s?.enabled ?? false);
  const active = useSlice('sound.effects', (s) => s?.active ?? 'off');
  const locked = useSlice('sound.effects', (s) => s?.locked ?? false);

  const select = (preset: EffectPreset) => {
    void rpc('sound.select_effect', { preset }).catch(() => {});
    if ((preset === 'custom' || locked) && !full) onToggleExpand();
  };

  return (
    <section className="sound-card">
      <div className="sound-card__head">
        <h4 className="sound-card__title">{t('sndFxTitle')}</h4>
        <div className="sound-card__tools">
          <button
            type="button"
            data-ui="sound-expand"
            className="sound-mini-btn"
            aria-label={full ? t('sndCollapse') : t('sndExpand')}
            onClick={onToggleExpand}
          >
            {full ? <MinimizeIcon size={12} /> : <ExpandIcon size={12} />}
          </button>
          {full && (
            <Switch
              checked={enabled}
              disabled={locked}
              label={t('sndFxTitle')}
              onChange={() => void rpc('sound.toggle_effects').catch(() => {})}
            />
          )}
        </div>
      </div>

      {full && (
        <div data-ui="sound-live" className="sound-live-banner">
          <span>
            {t('sndFxTitle')} · {t(PRESETS.find((p) => p.id === active)?.labelKey ?? 'sndFxOff')}
          </span>
          {locked && (
            <span data-ui="sound-locked" className="set-inline-row">
              <LockIcon size={13} />
              <span>{t('sndFxLocked')}</span>
              <Button
                variant="star"
                size="xs"
                pill
                onClick={() => {
                  void rpc('ui.set_sound_open', { open: false }).catch(() => {});
                  openStar({ intent: 'buy' });
                }}
              >
                {t('sndStarUnlock')}
              </Button>
            </span>
          )}
        </div>
      )}

      <div data-ui="sound-effects" role="radiogroup" className="sound-fx-grid">
        {PRESETS.map((preset) => {
          const isOn = active === preset.id;
          return (
            <button
              key={preset.id}
              type="button"
              role="radio"
              aria-checked={isOn}
              data-ui="sound-effect"
              data-value={preset.id}
              data-active={isOn ? 'true' : 'false'}
              className="sound-fx-tile"
              onClick={() => select(preset.id)}
            >
              <span>{t(preset.labelKey)}</span>
            </button>
          );
        })}
      </div>

      {full && !locked && <ManualEffects />}
    </section>
  );
});
