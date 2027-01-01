import { type MouseEventHandler, memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { useMobilePlayerOpen } from '../player/mobilePlayerOpen';
import { PlayerTransportRow, PlayerZone } from '../player/PlayerZones';
import { usePlaybackSeek } from '../player/usePlaybackSeek';
import { Seek } from '../ui';
import './DeckControls.css';

export const DeckSeek = memo(function DeckSeek({ paused = false }: { paused?: boolean }) {
  const t = useT();
  const { track, playback, bars, barsRef, onSeek, disconnected } = usePlaybackSeek(
    84,
    !paused,
    paused,
  );
  const trim = useSlice('settings.core', (s) =>
    track.urn ? (s?.track_trims?.[track.urn] ?? null) : null,
  );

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
        paused={paused}
        disconnected={disconnected}
        abLoop={playback.abLoop}
        trim={trim}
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
  const mobilePlayerOpen = useMobilePlayerOpen();
  return (
    <div
      data-ui="deck-controls"
      data-fit="tray"
      className="deck-round dk-controls"
      onContextMenu={onContextMenu}
    >
      <div className="dk-controls__seek">
        <DeckSeek paused={mobilePlayerOpen} />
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
