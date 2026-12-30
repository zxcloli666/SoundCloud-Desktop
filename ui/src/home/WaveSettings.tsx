import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  AudioLinesIcon,
  Chip,
  HeartIcon,
  ShieldIcon,
  SlidersIcon,
  WaveGenreFilter,
  WaveHideListenedToggle,
  WaveLanguageFilter,
} from '../ui';
import './WaveSettings.css';

export const WaveSettings = memo(function WaveSettings() {
  const t = useT();
  const hideLiked = useSlice('settings.core', (s) => s?.soundwave_hide_liked ?? false);
  const noRemixes = useSlice('settings.core', (s) => s?.soundwave_no_remixes ?? false);

  const openVibe = useCallback(() => {
    void rpc('library.search_prefs', { mode: 'vibe' }).catch(() => {});
    navigate('/search');
  }, []);

  return (
    <div data-ui="wave-settings" role="group" aria-label={t('homeWaveSettings')} className="ws-box">
      <div className="ws-head">
        <span className="ws-round" aria-hidden="true">
          <SlidersIcon size={13} />
        </span>
        <span className="ws-title">{t('homeWaveSettings')}</span>
      </div>
      <div className="ws-chips">
        <WaveHideListenedToggle />
        <Chip
          toggle
          active={hideLiked}
          icon={<HeartIcon size={12} filled={hideLiked} />}
          label={t('homeHideLiked')}
          onClick={() =>
            void rpc('settings.patch', { soundwave_hide_liked: !hideLiked }).catch(() => {})
          }
        />
        <Chip
          toggle
          active={noRemixes}
          dataUi="wave-no-remixes"
          icon={<ShieldIcon size={12} />}
          label={t('homeNoRemixes')}
          onClick={() =>
            void rpc('settings.patch', { soundwave_no_remixes: !noRemixes }).catch(() => {})
          }
        />
        <WaveGenreFilter />
        <WaveLanguageFilter />
        <Chip
          dataUi="vibe-search"
          icon={<AudioLinesIcon size={12} />}
          label={t('homeVibe')}
          title={t('homeVibeHint')}
          onClick={openVibe}
        />
      </div>
    </div>
  );
});
