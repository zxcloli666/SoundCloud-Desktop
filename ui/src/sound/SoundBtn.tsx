import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { SoundToken } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { AudioLinesIcon, MoonIcon, SlidersIcon, SparklesIcon } from '../ui';
import './sound.css';

const EMPTY: SoundToken[] = [];

function tokenLabel(token: SoundToken, t: (key: MessageKey) => string): string {
  switch (token.id) {
    case 'rate':
    case 'pitch':
      return token.text;
    case 'fx':
      return token.preset === 'slowed_reverb'
        ? t('sndFxSlowedReverb')
        : token.preset === 'sped_up'
          ? t('sndFxSpedUp')
          : token.preset === 'eight_d'
            ? t('sndFxEightDPreset')
            : token.preset === 'bass'
              ? t('sndFxBassPreset')
              : t('sndFxCustom');
    case 'eq':
      return 'EQ';
    case 'sleep':
      return 'Zzz';
    case 'loop':
      return 'A-B';
  }
}

function tokenIcon(token: SoundToken) {
  switch (token.id) {
    case 'fx':
      return <SparklesIcon size={13} />;
    case 'eq':
      return <AudioLinesIcon size={13} />;
    case 'sleep':
      return <MoonIcon size={13} />;
    default:
      return null;
  }
}

export const SoundBtn = memo(function SoundBtn() {
  const t = useT();
  const open = useSlice('ui.shell', (s) => s?.sound_open ?? false);
  const tokens = useSlice('sound.tokens', (s) => s?.tokens ?? EMPTY);
  const live = tokens.length > 0;
  const shown = tokens.slice(0, 2);

  return (
    <button
      type="button"
      data-ui="player-sound"
      data-state={open ? 'open' : 'closed'}
      data-live={live ? 'true' : undefined}
      aria-expanded={open}
      aria-label={t('sndTitle')}
      title={t('sndTitle')}
      className="sound-btn"
      onClick={() => void rpc('ui.toggle_sound').catch(() => {})}
    >
      <span className="sound-faders">
        <SlidersIcon size={15} />
      </span>
      {!live && <span className="sound-name">{t('sndButton')}</span>}
      {shown.map((tok) => (
        <span key={tok.id} className="sound-token">
          {tokenIcon(tok)}
          <span>{tokenLabel(tok, t)}</span>
        </span>
      ))}
    </button>
  );
});
