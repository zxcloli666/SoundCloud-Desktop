import { memo, useCallback, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { EffectsSection } from './EffectsSection';
import { EqSection } from './EqSection';
import { SoundHead } from './SoundHead';
import { PitchControl, RateControl } from './SoundPace';
import { LoopControl, SleepControl } from './SoundTimers';
import { TrackTrimControl } from './TrackTrimControl';
import './sound.css';
import './sound-controls.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export const SoundConsole = memo(function SoundConsole() {
  const open = useSlice('ui.shell', (s) => s?.sound_open ?? false);
  const section = useSlice('ui.shell', (s) => s?.sound_section ?? 'main');

  const close = useCallback(
    () => void rpc('ui.set_sound_open', { open: false }).catch(() => {}),
    [],
  );

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') close();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, close]);

  if (!open) return null;

  return createPortal(
    <div
      className="sound-overlay"
      onPointerDown={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <ProfileScope id="sound-console">
        <div data-ui="sound-console" data-glass="true" className="sound-pop">
          <SoundHead />
          <div data-ui="sound-view" data-view={section} className="sound-main">
            {section !== 'eq' && <EffectsSection full={section === 'effects'} />}
            {section !== 'effects' && <EqSection full={section === 'eq'} />}
          </div>
          <div className="sound-rule" />
          <div className="sound-foot">
            <RateControl />
            <PitchControl />
            <SleepControl />
            <LoopControl />
            <TrackTrimControl />
          </div>
        </div>
      </ProfileScope>
    </div>,
    portalRoot(),
  );
});
