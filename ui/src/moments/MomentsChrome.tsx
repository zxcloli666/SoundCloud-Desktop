import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { WaveGenreFilter, WaveHideListenedToggle, WaveLanguageFilter } from '../ui';
import { MomentsVolume } from './MomentsVolume';

const LiveDot = memo(function LiveDot() {
  const live = useSlice('player.preview', (p) => p?.kind === 'moment' && p.phase === 'playing');
  return <span className={live ? 'mo-top__dot is-live' : 'mo-top__dot'} aria-hidden="true" />;
});

export const MomentsFilters = memo(function MomentsFilters() {
  return (
    <>
      <WaveHideListenedToggle />
      <WaveGenreFilter />
      <WaveLanguageFilter />
      <MomentsVolume />
    </>
  );
});

export const MomentsTopBar = memo(function MomentsTopBar() {
  const t = useT();
  return (
    <header className="mo-top">
      <div className="mo-top__left">
        <LiveDot />
        <h1 className="mo-top__title">{t('moTitle')}</h1>
      </div>
      <div className="mo-top__filters" data-no-drag="">
        <MomentsFilters />
      </div>
    </header>
  );
});
