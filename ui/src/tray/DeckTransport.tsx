import { memo } from 'react';
import { rpc, useConnectionStatus, useSlice } from '../core';
import type { RepeatMode } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  IconButton,
  NextIcon,
  PauseIcon,
  PlayIcon,
  PrevIcon,
  RepeatIcon,
  ShuffleIcon,
} from '../ui';
import './DeckTransport.css';

type TransportState = {
  hasTrack: boolean;
  playing: boolean;
};

function sameTransport(a: TransportState, b: TransportState): boolean {
  return a.hasTrack === b.hasTrack && a.playing === b.playing;
}

type QueueModes = {
  shuffle: boolean;
  repeat: RepeatMode;
};

function sameModes(a: QueueModes, b: QueueModes): boolean {
  return a.shuffle === b.shuffle && a.repeat === b.repeat;
}

export const DeckTransport = memo(function DeckTransport() {
  const t = useT();
  const connection = useConnectionStatus();
  const loading = useSlice('player.deck', (d) => d?.loading ?? false);
  const state = useSlice(
    'player.now',
    (now): TransportState => ({
      hasTrack: now?.track !== null && now?.track !== undefined,
      playing: now?.playing ?? false,
    }),
    sameTransport,
  );
  const modes = useSlice(
    'player.queue',
    (q): QueueModes => ({
      shuffle: q?.shuffle ?? false,
      repeat: q?.repeat ?? 'off',
    }),
    sameModes,
  );

  const disabled = connection === 'disconnected' || !state.hasTrack;
  const repeatActive = modes.repeat !== 'off';

  return (
    <div className="dk-transport" data-ui="tray-transport">
      <IconButton
        variant="key"
        size="sm"
        active={modes.shuffle}
        led
        disabled={disabled}
        aria-label={t('shuffle')}
        aria-pressed={modes.shuffle}
        icon={<ShuffleIcon size={13} />}
        onClick={() => void rpc('player.toggle_shuffle').catch(() => {})}
      />
      <IconButton
        variant="key"
        size="lg"
        disabled={disabled}
        aria-label={t('prev')}
        icon={<PrevIcon size={14} />}
        onClick={() => void rpc('player.prev').catch(() => {})}
      />
      <IconButton
        variant="primary"
        size="hero"
        disabled={disabled}
        aria-label={state.playing ? t('pause') : t('play')}
        data-ui="play-button"
        icon={
          loading ? (
            <span className="dk-spinner" aria-hidden="true" />
          ) : state.playing ? (
            <PauseIcon size={15} />
          ) : (
            <PlayIcon size={15} />
          )
        }
        onClick={() => void rpc('player.toggle').catch(() => {})}
      />
      <IconButton
        variant="key"
        size="lg"
        disabled={disabled}
        aria-label={t('next')}
        icon={<NextIcon size={14} />}
        onClick={() => void rpc('player.next').catch(() => {})}
      />
      <IconButton
        variant="key"
        size="sm"
        active={repeatActive}
        led
        disabled={disabled}
        aria-label={modes.repeat === 'one' ? t('repeatOne') : t('repeat')}
        aria-pressed={repeatActive}
        icon={<RepeatIcon size={13} one={modes.repeat === 'one'} />}
        onClick={() => void rpc('player.toggle_repeat').catch(() => {})}
      />
    </div>
  );
});
