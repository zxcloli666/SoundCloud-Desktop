import { memo, useCallback, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useMobileUi, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { MobileSheet } from '../ui';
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

const SoundBody = memo(function SoundBody() {
  const section = useSlice('ui.shell', (s) => s?.sound_section ?? 'main');

  return (
    <>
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
    </>
  );
});

const SoundSheet = memo(function SoundSheet({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const t = useT();
  return (
    <MobileSheet
      open={open}
      onClose={onClose}
      panelClassName="sound-pop sound-sheet-panel"
      role="dialog"
      ariaLabel={t('sndTitle')}
      dataUi="sound-console"
      zIndex={150}
      expandedGap={20}
      dragSelector=".msheet__grab, [data-sheet-drag], .sound-head"
    >
      <div className="sound-sheet-scroll">
        <ProfileScope id="sound-console">
          <SoundBody />
        </ProfileScope>
      </div>
    </MobileSheet>
  );
});

export const SoundConsole = memo(function SoundConsole() {
  const open = useSlice('ui.shell', (s) => s?.sound_open ?? false);
  const mobile = useMobileUi();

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

  if (mobile) return <SoundSheet open={open} onClose={close} />;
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
          <SoundBody />
        </div>
      </ProfileScope>
    </div>,
    portalRoot(),
  );
});
