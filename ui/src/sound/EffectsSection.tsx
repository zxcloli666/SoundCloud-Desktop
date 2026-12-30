import { memo, useMemo } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { openStar } from '../star';
import { Button, LockIcon, Switch } from '../ui';
import { EffectCanvas } from './EffectCanvas';
import { EffectsManual } from './EffectsManual';
import { EffectTiles } from './EffectTiles';
import { ExpandBtn } from './ExpandBtn';
import { type EffectVisualScene, QUIET_EFFECT_SCENE, TEASER_EFFECT_SCENE } from './effectScene';
import './sound-effects.css';

const LockedBanner = memo(function LockedBanner() {
  const t = useT();
  const caps = useCapabilities();
  return (
    <div data-ui="sound-locked" className="sound-locked">
      <LockIcon size={13} />
      <p>{t('sndFxLocked')}</p>
      {caps.payments && (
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
      )}
    </div>
  );
});

const LiveEffect = memo(function LiveEffect({ locked }: { locked: boolean }) {
  const enabled = useSlice('sound.effects', (s) => s?.enabled ?? false);
  const reverb = useSlice('sound.effects', (s) => s?.reverb ?? 0);
  const room = useSlice('sound.effects', (s) => s?.room ?? 0.5);
  const warmth = useSlice('sound.effects', (s) => s?.warmth ?? 0.55);
  const eightD = useSlice('sound.effects', (s) => s?.eight_d ?? false);
  const eightDHz = useSlice('sound.effects', (s) => s?.eight_d_hz ?? 0.15);
  const bassDb = useSlice('sound.effects', (s) => s?.bass_db ?? 0);
  const rate = useSlice('player.now', (s) => s?.rate ?? 1);

  const scene = useMemo<EffectVisualScene>(() => {
    if (locked) return TEASER_EFFECT_SCENE;
    return enabled ? { reverb, room, warmth, eightD, eightDHz, bassDb, rate } : QUIET_EFFECT_SCENE;
  }, [locked, enabled, reverb, room, warmth, eightD, eightDHz, bassDb, rate]);

  return (
    <div data-ui="sound-live" className="sound-live">
      <EffectCanvas scene={scene} className="sound-fx-canvas" />
      {locked && <LockedBanner />}
    </div>
  );
});

export const EffectsSection = memo(function EffectsSection({ full }: { full: boolean }) {
  const t = useT();
  const locked = useSlice('sound.effects', (s) => s?.locked ?? false);
  const enabled = useSlice('sound.effects', (s) => s?.enabled ?? false);

  return (
    <section className="sound-col" aria-label={t('sndFxTitle')}>
      <div className="sound-col__head">
        <span className="sound-label">{t('sndFxTitle')}</span>
        <ExpandBtn full={full} section="effects" />
        <span className="sound-col__gap" />
        {full && (
          <Switch
            checked={enabled && !locked}
            disabled={locked}
            label={t('sndFxToggle')}
            onChange={() => void rpc('sound.toggle_effects').catch(() => {})}
          />
        )}
      </div>
      {full && <LiveEffect locked={locked} />}
      <EffectTiles locked={locked} full={full} />
      {full && <EffectsManual locked={locked} />}
    </section>
  );
});
