import { type MouseEventHandler, memo } from 'react';
import { useT } from '../i18n';
import { PlayerTransportRow, PlayerZone } from '../player/PlayerZones';
import { usePlaybackSeek } from '../player/usePlaybackSeek';
import { Seek } from '../ui';
import './DeckControls.css';

const DeckSeek = memo(function DeckSeek() {
  const t = useT();
  const { track, playback, bars, barsRef, onSeek, disconnected } = usePlaybackSeek(84);

  return (
    <div data-ui="deck-seek" className="dk-seek">
      <Seek
        trackUrn={track.urn}
        variant="waveform"
        bars={bars}
        barsRef={barsRef}
        liveClock
        playing={playback.playing}
        durationSec={track.durationSec}
        disabled={disconnected || !track.urn}
        disconnected={disconnected}
        abLoop={playback.abLoop}
        showTimes
        timesLayout="overlay"
        dataUi="deck-seek-bar"
        ariaLabel={t('seek')}
        onSeek={onSeek}
        className="dk-seek__capsule"
      />
    </div>
  );
});

export const DeckControls = memo(function DeckControls({
  onContextMenu,
}: {
  onContextMenu?: MouseEventHandler;
}) {
  return (
    <div
      data-ui="deck-controls"
      data-fit="tray"
      className="deck-round dk-controls"
      onContextMenu={onContextMenu}
    >
      <div className="dk-controls__seek">
        <DeckSeek />
      </div>
      <div className="dk-controls__transport">
        <PlayerTransportRow surface="deck" />
      </div>
      <div data-ui="deck-tray" className="dk-controls__tray">
        <PlayerZone surface="deck" zone="left" className="dk-controls__group" />
        <PlayerZone surface="deck" zone="right" className="dk-controls__group" />
      </div>
    </div>
  );
});
