import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { VoiceTileUi } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { openStar } from '../../star';
import { PlayIcon, SparklesIcon, StarIcon } from '../../ui';
import { VxStop } from '../../voice/icons';
import { VoiceAvatar } from '../../voice/VoiceAvatar';
import { VOICES } from '../../voice/voices';
import { SettingsButton, SettingsCard } from '../primitives';
import { VoiceTile } from './VoiceTile';

const EMPTY_VOICES: VoiceTileUi[] = [];

export const VoiceLocked = memo(function VoiceLocked() {
  const t = useT();
  const loli = VOICES.loli;
  const speaking = useSlice('voice.preview', (p) => p?.playing === 'loli');
  const voices = useSlice('ui.voice_settings_voices', (v) => v?.voices ?? EMPTY_VOICES);

  const toggleLoli = () => void rpc('ui.voice_toggle_preview', { voice: 'loli' }).catch(() => {});

  return (
    <>
      <section data-ui="voice-locked" className="vs-locked">
        <div className="vs-locked__row">
          <button
            type="button"
            onClick={toggleLoli}
            aria-label={t('vsLockedListen')}
            className="vs-locked__avatar-btn"
          >
            <VoiceAvatar voice={loli} size={136} speaking={speaking} />
            <span className="vs-locked__play">
              {speaking ? <VxStop size={12} /> : <PlayIcon size={14} />}
            </span>
          </button>

          <div style={{ minWidth: 0, flex: 1 }}>
            <span className="vs-locked__badge">
              <SparklesIcon size={10} />
              {t('vsLockedBadge')}
            </span>
            <h2 className="vs-locked__title">{t('vsLockedTitle')}</h2>
            <p className="vs-locked__sub">{t('vsLockedSub')}</p>
            <div className="vs-locked__chips">
              <span className="vs-locked__chip">{t('vxQuote', { text: t('vsLockedExPlay') })}</span>
              <span className="vs-locked__chip">
                {t('vxQuote', { text: t('vsLockedExVolume') })}
              </span>
              <span className="vs-locked__chip">{t('vxQuote', { text: t('vsLockedExLike') })}</span>
            </div>
            <div className="vs-locked__actions">
              <SettingsButton
                tone="brand"
                icon={<StarIcon size={13} />}
                label={t('stStarStatus')}
                onClick={() => openStar({ intent: 'buy' })}
              />
              <SettingsButton
                icon={speaking ? <VxStop size={11} /> : <PlayIcon size={12} />}
                label={speaking ? t('vsVoiceStopPreview') : t('vsLockedListen')}
                onClick={toggleLoli}
              />
            </div>
          </div>
        </div>
      </section>

      <SettingsCard title={t('vsLockedVoices')} icon={<SparklesIcon size={17} />}>
        <div role="radiogroup" aria-label={t('vsLockedVoices')} className="vs-voices-grid">
          {voices.map((tile) => (
            <VoiceTile key={tile.id} tile={tile} selected={false} locked />
          ))}
        </div>
      </SettingsCard>
    </>
  );
});
