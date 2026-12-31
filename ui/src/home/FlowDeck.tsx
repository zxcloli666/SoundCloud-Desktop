import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { useLayoutContextMenu } from '../player/LayoutContextMenu';
import { PlayerZoneBoard } from '../player/PlayerZones';
import { WaveConstructorModal } from './cosmos';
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
  const hideSides = useSlice('settings.desktop', (s) => s?.hide_flowdeck_sides ?? false);
  const layoutMenu = useLayoutContextMenu('deck');

  if (!authenticated) return null;

  return (
    <section data-ui="soundwave" className={hideSides ? 'fl-deck is-sides-hidden' : 'fl-deck'}>
      <div className="fl-deck__grid">
        {!hideSides && (
          <div className="wv-pane">
            <ProfileScope id="home-wave">
              <WavePane />
            </ProfileScope>
            <ProfileScope id="home-lyrics">
              <LyricCurrent />
            </ProfileScope>
          </div>
        )}

        <div className="fl-deck__center">
          <ProfileScope id="home-deck">
            {hasTrack ? (
              <PlayerZoneBoard surface="deck">
                <DeckHeading />
                <DeckCover />
                <DeckTitle onContextMenu={layoutMenu.onContextMenu} />
                <DeckControls onContextMenu={layoutMenu.onContextMenu} />
              </PlayerZoneBoard>
            ) : (
              <DeckIdle />
            )}
          </ProfileScope>
          {hasTrack && <LyricInline />}
        </div>

        {!hideSides && (
          <aside className="fl-deck__aside">
            <ProfileScope id="home-up-next">
              <DeckAside idle={!hasTrack} />
            </ProfileScope>
            <WaveSettings />
            <LyricNext />
          </aside>
        )}
      </div>
      {layoutMenu.menu}
      <WaveConstructorModal />
    </section>
  );
});
