import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { DeckAside } from './DeckAside';
import { DeckCover, DeckHeading, DeckIdle, DeckTitle } from './DeckCenter';
import { DeckControls } from './DeckControls';
import { LyricCurrent, LyricInline, LyricNext } from './DeckLyrics';
import { WavePane } from './WavePane';
import { WaveSettings } from './WaveSettings';
import './FlowDeck.css';

export const FlowDeck = memo(function FlowDeck() {
  const authenticated = useSlice('ui.home_layout', (l) => l?.authenticated ?? false);
  const hasTrack = useSlice('ui.player_track', (v) => Boolean(v?.urn));

  if (!authenticated) return null;

  return (
    <section data-ui="soundwave" className="fl-deck">
      <div className="fl-deck__grid">
        <div className="wv-pane">
          <ProfileScope id="home-wave">
            <WavePane />
          </ProfileScope>
          <ProfileScope id="home-lyrics">
            <LyricCurrent />
          </ProfileScope>
        </div>

        <div className="fl-deck__center">
          <ProfileScope id="home-deck">
            {hasTrack ? (
              <>
                <DeckHeading />
                <DeckCover />
                <DeckTitle />
                <DeckControls />
              </>
            ) : (
              <DeckIdle />
            )}
          </ProfileScope>
          {hasTrack && <LyricInline />}
        </div>

        <aside className="fl-deck__aside">
          <ProfileScope id="home-up-next">
            <DeckAside idle={!hasTrack} />
          </ProfileScope>
          <WaveSettings />
          <LyricNext />
        </aside>
      </div>
    </section>
  );
});
