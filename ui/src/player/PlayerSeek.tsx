import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { Seek } from '../ui';
import { useMobilePlayerOpen } from './mobilePlayerOpen';
import { usePlaybackSeek } from './usePlaybackSeek';

export const PlayerSeek = memo(function PlayerSeek() {
  const t = useT();
  const mobilePlayerOpen = useMobilePlayerOpen();
  const seekStyle = useSlice('settings.desktop', (s) => s?.player_seek_style ?? 'waveform');
  const { track, playback, bars, barsRef, onSeek, disconnected } = usePlaybackSeek(
    96,
    seekStyle === 'waveform' && !mobilePlayerOpen,
    mobilePlayerOpen,
  );
  const trim = useSlice('settings.core', (s) =>
    track.urn ? (s?.track_trims?.[track.urn] ?? null) : null,
  );

  if (!track.urn) {
    return (
      <Seek
        variant={seekStyle}
        durationSec={0}
        disabled
        disconnected={disconnected}
        showTimes
        timesLayout="inline"
        dataUi="player-seek"
        ariaLabel={t('seek')}
        onSeek={onSeek}
      />
    );
  }

  return (
    <Seek
      trackUrn={track.urn}
      variant={seekStyle}
      bars={seekStyle === 'waveform' ? bars : undefined}
      barsRef={seekStyle === 'waveform' ? barsRef : undefined}
      liveClock
      playing={playback.playing}
      durationSec={track.durationSec}
      disabled={disconnected}
      paused={mobilePlayerOpen}
      disconnected={disconnected}
      abLoop={playback.abLoop}
      trim={trim}
      showTimes
      timesLayout="inline"
      toggleRemaining
      dataUi="player-seek"
      ariaLabel={t('seek')}
      onSeek={onSeek}
    />
  );
});
