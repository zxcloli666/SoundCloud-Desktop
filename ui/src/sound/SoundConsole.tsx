import { memo, useCallback, useEffect } from 'react';
import { createPortal } from 'react-dom';
import { rpc, useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CloseIcon, IconButton } from '../ui';
import { EffectsSection } from './EffectsSection';
import { EqSection } from './EqSection';
import { SoundFooter } from './SoundFooter';
import './sound.css';
import './sound-controls.css';

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

const SoundHeader = memo(function SoundHeader({ onClose }: { onClose: () => void }) {
  const t = useT();
  const changed = useSlice('sound.tokens', (s) => s?.changed ?? false);
  const saved = useSlice('sound.track', (s) => s?.saved ?? false);
  const hasTrack = useSlice('player.now', (s) => Boolean(s?.track));
  const quality = useSlice('player.now', (s) => s?.quality ?? null);

  return (
    <div className="sound-head">
      <h3 className="sound-head__title">{t('sndTitle')}</h3>
      {quality && <span className="set-chip">{quality.toUpperCase()}</span>}
      <div className="sound-head__acts">
        {changed && (
          <button
            type="button"
            data-ui="sound-reset"
            className="set-btn"
            data-tone="quiet"
            onClick={() => void rpc('sound.reset').catch(() => {})}
          >
            {t('sndReset')}
          </button>
        )}
        {hasTrack && (
          <button
            type="button"
            data-ui="sound-remember"
            aria-pressed={saved}
            title={saved ? t('sndRememberHintOn') : t('sndRememberHintOff')}
            className="set-btn"
            data-tone={saved ? 'accent' : undefined}
            onClick={() => void rpc(saved ? 'sound.forget' : 'sound.remember').catch(() => {})}
          >
            {t('sndRemember')}
          </button>
        )}
        <IconButton
          variant="ghost"
          size="sm"
          aria-label={t('close')}
          icon={<CloseIcon size={14} />}
          onClick={onClose}
        />
      </div>
    </div>
  );
});

export const SoundConsole = memo(function SoundConsole() {
  const open = useSlice('ui.shell', (s) => s?.soundOpen ?? false);
  const section = useSlice('ui.shell', (s) => s?.soundSection ?? 'main');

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

  const toggleSection = (target: 'eq' | 'effects') => {
    const next = section === target ? 'main' : target;
    void rpc('ui.open_sound_section', { section: next }).catch(() => {});
  };

  return createPortal(
    <div
      className="sound-overlay"
      onClick={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <ProfileScope id="sound-console">
        <div data-ui="sound-console" data-glass="true" className="sound-pop">
          <SoundHeader onClose={close} />
          <div data-ui="sound-view" data-view={section} className="sound-main">
            {section !== 'eq' && (
              <EffectsSection
                full={section === 'effects'}
                onToggleExpand={() => toggleSection('effects')}
              />
            )}
            {section !== 'effects' && (
              <EqSection full={section === 'eq'} onToggleExpand={() => toggleSection('eq')} />
            )}
          </div>
          <SoundFooter />
        </div>
      </ProfileScope>
    </div>,
    portalRoot(),
  );
});
