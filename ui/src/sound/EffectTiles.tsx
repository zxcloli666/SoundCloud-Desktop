import { type KeyboardEvent, memo, useMemo } from 'react';
import { rpc, useSlice } from '../core';
import type { EffectPreset, EffectScene } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { LockIcon } from '../ui';
import { EffectCanvas } from './EffectCanvas';
import { type EffectVisualScene, QUIET_EFFECT_SCENE } from './effectScene';

const TILES: ReadonlyArray<{ id: EffectPreset; label: MessageKey }> = [
  { id: 'off', label: 'sndFxOff' },
  { id: 'slowed_reverb', label: 'sndFxSlowedReverb' },
  { id: 'sped_up', label: 'sndFxSpedUp' },
  { id: 'eight_d', label: 'sndFxEightDPreset' },
  { id: 'bass', label: 'sndFxBassPreset' },
  { id: 'custom', label: 'sndFxCustom' },
];

const EMPTY: ReadonlyArray<EffectScene> = [];
const STEPS: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

function moveFocus(event: KeyboardEvent<HTMLDivElement>) {
  const step = STEPS[event.key];
  if (!step) return;
  const radios = [...event.currentTarget.querySelectorAll<HTMLElement>('[role="radio"]')];
  const at = radios.indexOf(document.activeElement as HTMLElement);
  if (at < 0) return;
  event.preventDefault();
  radios[(at + step + radios.length) % radios.length]?.focus();
}

function sceneOf(item: EffectScene): EffectVisualScene {
  return {
    reverb: item.reverb,
    room: item.room,
    warmth: item.warmth,
    eightD: item.eight_d,
    eightDHz: item.eight_d_hz,
    bassDb: item.bass_db,
    rate: item.rate,
  };
}

export const EffectTiles = memo(function EffectTiles({
  locked,
  full,
}: {
  locked: boolean;
  full: boolean;
}) {
  const t = useT();
  const active = useSlice('sound.effects', (s) => s?.active ?? 'off');
  const reverb = useSlice('sound.effects', (s) => s?.reverb ?? 0);
  const room = useSlice('sound.effects', (s) => s?.room ?? 0.5);
  const warmth = useSlice('sound.effects', (s) => s?.warmth ?? 0.55);
  const eightD = useSlice('sound.effects', (s) => s?.eight_d ?? false);
  const eightDHz = useSlice('sound.effects', (s) => s?.eight_d_hz ?? 0.15);
  const bassDb = useSlice('sound.effects', (s) => s?.bass_db ?? 0);
  const catalog = useSlice('sound.catalog', (c) => c?.effects ?? EMPTY);

  const scenes = useMemo(() => {
    const map = new Map<EffectPreset, EffectVisualScene>();
    for (const item of catalog) map.set(item.preset, sceneOf(item));
    map.set('custom', { reverb, room, warmth, eightD, eightDHz, bassDb, rate: 1 });
    return map;
  }, [catalog, reverb, room, warmth, eightD, eightDHz, bassDb]);

  const pick = (id: EffectPreset) => {
    const allowed = !locked || id === 'off';
    if (allowed) void rpc('sound.select_effect', { preset: id }).catch(() => {});
    if (!full && (!allowed || id === 'custom')) {
      void rpc('ui.open_sound_section', { section: 'effects' }).catch(() => {});
    }
  };

  return (
    <div
      role="radiogroup"
      data-ui="sound-effects"
      aria-label={t('sndFxTitle')}
      data-full={full ? 'true' : undefined}
      className="sound-tiles"
      onKeyDown={moveFocus}
    >
      {TILES.map(({ id, label }) => {
        const on = active === id;
        const shut = locked && id !== 'off';
        return (
          <button
            key={id}
            type="button"
            role="radio"
            data-ui="sound-effect"
            data-value={id}
            aria-checked={on}
            aria-label={t(label)}
            title={t(label)}
            tabIndex={on ? 0 : -1}
            className="sound-tile"
            onClick={() => pick(id)}
          >
            <span className="sound-tile__art">
              <EffectCanvas
                scene={scenes.get(id) ?? QUIET_EFFECT_SCENE}
                className={shut ? 'sound-fx-canvas is-dim' : 'sound-fx-canvas'}
              />
            </span>
            {shut && (
              <span className="sound-tile__lock" aria-hidden="true">
                <LockIcon size={10} />
              </span>
            )}
            <span className="sound-tile__label">{t(label)}</span>
          </button>
        );
      })}
    </div>
  );
});
