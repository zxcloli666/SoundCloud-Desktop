import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import {
  Button,
  CloseIcon,
  Empty,
  IconButton,
  MusicNoteIcon,
  QueueIcon,
  resolveTrackDisplay,
  WaveIcon,
} from '../ui';

type QueueView = {
  tracks: ReadonlyArray<string>;
  currentIdx: number;
};

const EMPTY_TRACKS: ReadonlyArray<string> = [];

function sameQueue(a: QueueView, b: QueueView): boolean {
  if (a.currentIdx !== b.currentIdx || a.tracks.length !== b.tracks.length) return false;
  for (let i = 0; i < a.tracks.length; i += 1) {
    if (a.tracks[i] !== b.tracks[i]) return false;
  }
  return true;
}

const QueueTrackRow = memo(function QueueTrackRow({
  urn,
  index,
  tone,
}: {
  urn: string;
  index: number;
  tone: 'played' | 'now' | 'next';
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (v) => v);
  const local = useSlice(`local_track:${urn}`, (v) => v);
  const info = resolveTrackDisplay(track, local, urn);

  return (
    <button
      type="button"
      data-ui="queue-item"
      data-tone={tone}
      className="sh-q-item"
      onClick={() => void rpc('player.play_index', { index }).catch(() => {})}
    >
      <span className="sh-q-item__art">
        {info.cover ? (
          <img src={info.cover} alt="" decoding="async" />
        ) : (
          <MusicNoteIcon size={14} />
        )}
      </span>
      <span className="sh-q-item__copy">
        <span className="sh-q-item__title">{info.title}</span>
        {info.artist && <span className="sh-q-item__artist">{info.artist}</span>}
      </span>
      {tone === 'now' && <span className="sh-q-item__now">{t('play')}</span>}
    </button>
  );
});

const QueueDrawerOpen = memo(function QueueDrawerOpen() {
  const t = useT();
  const { tracks, currentIdx } = useSlice(
    'player.queue',
    (q): QueueView => ({
      tracks: q?.tracks ?? EMPTY_TRACKS,
      currentIdx: q?.index ?? -1,
    }),
    sameQueue,
  );

  return (
    <aside data-ui="queue" data-state="open" className="sh-queue">
      <div className="sh-queue__head">
        <span className="sh-queue__title">
          <QueueIcon size={15} />
          <span>{t('queue')}</span>
          {tracks.length > 0 && <span className="sh-queue__count">{tracks.length}</span>}
        </span>
        <div className="sh-queue__acts">
          {tracks.length > 0 && (
            <Button
              variant="ghost"
              size="xs"
              data-ui="queue-clear"
              onClick={() => void rpc('player.queue_clear').catch(() => {})}
            >
              {t('clear')}
            </Button>
          )}
          <IconButton
            variant="ghost"
            size="sm"
            data-ui="queue-close"
            aria-label={t('close')}
            icon={<CloseIcon size={11} />}
            onClick={() => void rpc('ui.set_queue_open', { open: false }).catch(() => {})}
          />
        </div>
      </div>
      <div className="sh-queue__body">
        {tracks.length === 0 ? (
          <Empty
            compact
            dataUi="queue-empty"
            icon={<QueueIcon size={20} />}
            title={t('queueEmpty')}
            hint={t('queueEmptyHint')}
            actionLabel={t('playWave')}
            actionIcon={<WaveIcon size={13} />}
            onAction={() => void rpc('library.play_station', { station: 'wave' }).catch(() => {})}
          />
        ) : (
          tracks
            .slice(0, 60)
            .map((urn, idx) => (
              <QueueTrackRow
                key={`${urn}:${idx}`}
                urn={urn}
                index={idx}
                tone={idx < currentIdx ? 'played' : idx === currentIdx ? 'now' : 'next'}
              />
            ))
        )}
      </div>
    </aside>
  );
});

export const QueueDrawer = memo(function QueueDrawer() {
  const open = useSlice('ui.shell', (s) => s?.queueOpen ?? false);

  useEffect(() => {
    document.documentElement.style.setProperty('--right-dock', open ? '332px' : '0px');
    return () => {
      document.documentElement.style.setProperty('--right-dock', '0px');
    };
  }, [open]);

  if (!open) return null;
  return <QueueDrawerOpen />;
});
