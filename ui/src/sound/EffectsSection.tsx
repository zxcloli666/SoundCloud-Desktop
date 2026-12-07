import { memo, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { EffectPreset, EffectScene } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { openStar } from '../star';
import { Button, ExpandIcon, LockIcon, MinimizeIcon, Switch } from '../ui';
import { EffectCanvas } from './EffectCanvas';
import { type EffectVisualScene, QUIET_EFFECT_SCENE, TEASER_EFFECT_SCENE } from './effectScene';
import './sound-effects.css';

const PRESETS: ReadonlyArray<{ id: EffectPreset; labelKey: MessageKey }> = [
  { id: 'off', labelKey: 'sndFxOff' },
  { id: 'slowedReverb', labelKey: 'sndFxSlowedReverb' },
  { id: 'spedUp', labelKey: 'sndFxSpedUp' },
  { id: 'eightD', labelKey: 'sndFxEightDPreset' },
  { id: 'bass', labelKey: 'sndFxBassPreset' },
  { id: 'custom', labelKey: 'sndFxCustom' },
];

const EMPTY_SCENES: ReadonlyArray<EffectScene> = [];

function toVisualScene(scene: EffectScene | undefined): EffectVisualScene {
  if (!scene) return QUIET_EFFECT_SCENE;
  return {
    reverb: scene.reverb,
    room: scene.room,
    eightD: scene.eightD,
    eightDHz: scene.eightDHz,
    bassDb: scene.bassDb,
    rate: scene.rate,
  };
}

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

const LiveEffectPreview = memo(function LiveEffectPreview({
  active,
  locked,
  scene,
}: {
  active: EffectPreset;
  locked: boolean;
  scene: EffectVisualScene;
}) {
  const t = useT();
  const label = PRESETS.find((p) => p.id === active)?.labelKey ?? 'sndFxOff';

  return (
    <div data-ui="sound-live" className="sound-live-stage">
      <EffectCanvas scene={scene} className="sound-fx-canvas" />
      <span className="sound-live-stage__badge">
        {t('sndFxTitle')} · {t(label)}
      </span>
      {locked && (
        <div data-ui="sound-locked" className="sound-live-stage__lock">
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
        </div>
      )}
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
  const reverb = useSlice('sound.effects', (s) => s?.reverb ?? 0);
  const room = useSlice('sound.effects', (s) => s?.room ?? 0.5);
  const eightD = useSlice('sound.effects', (s) => s?.eightD ?? false);
  const eightDHz = useSlice('sound.effects', (s) => s?.eightDHz ?? 0.15);
  const bassDb = useSlice('sound.effects', (s) => s?.bassDb ?? 0);
  const rate = useSlice('player.now', (n) => n?.rate ?? 1);
  const catalogEffects = useSlice('sound.catalog', (c) => c?.effects ?? EMPTY_SCENES);

  const liveScene = useMemo<EffectVisualScene>(() => {
    if (locked) return TEASER_EFFECT_SCENE;
    return enabled ? { reverb, room, eightD, eightDHz, bassDb, rate } : QUIET_EFFECT_SCENE;
  }, [locked, enabled, reverb, room, eightD, eightDHz, bassDb, rate]);

  const tileScenes = useMemo(() => {
    const map = new Map<EffectPreset, EffectVisualScene>();
    for (const item of catalogEffects) {
      map.set(item.preset, toVisualScene(item));
    }
    return map;
  }, [catalogEffects]);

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

      {full && <LiveEffectPreview active={active} locked={locked} scene={liveScene} />}

      <div data-ui="sound-effects" role="radiogroup" className="sound-fx-grid">
        {PRESETS.map((preset) => {
          const isOn = active === preset.id;
          const scene =
            preset.id === 'custom'
              ? isOn
                ? liveScene
                : QUIET_EFFECT_SCENE
              : (tileScenes.get(preset.id) ?? QUIET_EFFECT_SCENE);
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
              <span className="sound-fx-tile__art">
                <EffectCanvas
                  scene={scene}
                  className={
                    locked
                      ? 'sound-fx-canvas is-dim'
                      : isOn
                        ? 'sound-fx-canvas'
                        : 'sound-fx-canvas is-idle'
                  }
                />
              </span>
              {locked && (
                <span className="sound-fx-tile__lock" aria-hidden="true">
                  <LockIcon size={10} />
                </span>
              )}
              <span className="sound-fx-tile__label">{t(preset.labelKey)}</span>
            </button>
          );
        })}
      </div>

      {full && !locked && <ManualEffects />}
    </section>
  );
});
