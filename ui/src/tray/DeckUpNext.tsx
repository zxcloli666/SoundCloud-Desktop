import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { ChevronRightIcon, resolveTrackDisplay, WaveIcon } from '../ui';
import './DeckUpNext.css';

type NextTarget = {
  urn: string | null;
  isLoop: boolean;
};

function sameTarget(a: NextTarget, b: NextTarget): boolean {
  return a.urn === b.urn && a.isLoop === b.isLoop;
}

const DeckUpNextRow = memo(function DeckUpNextRow({
  urn,
  isLoop,
}: {
  urn: string;
  isLoop: boolean;
}) {
  const t = useT();
  const track = useSlice(`track:${urn}`, (v) => v);
  const local = useSlice(`local_track:${urn}`, (v) => v);
  const info = resolveTrackDisplay(track, local, urn);
  const line = info.artist ? `${info.title} · ${info.artist}` : info.title;

  const activate = () => {
    if (isLoop) void rpc('player.seek', { pos: 0 }).catch(() => {});
    else void rpc('player.next').catch(() => {});
  };

  return (
    <button type="button" className="dk-upnext" data-ui="tray-up-next" onClick={activate}>
      <span className="dk-upnext-thumb">
        {info.cover ? (
          <img src={info.cover} alt="" width={22} height={22} />
        ) : (
          <span className="dk-upnext-empty" aria-hidden="true">
            <WaveIcon size={11} />
          </span>
        )}
      </span>
      <span className="dk-upnext-text">
        <span className="dk-upnext-kicker">{isLoop ? t('loop') : t('upNext')}</span>
        <span className="dk-upnext-name">{line}</span>
      </span>
      <span className="dk-upnext-chev" aria-hidden="true">
        <ChevronRightIcon size={12} />
      </span>
    </button>
  );
});

export const DeckUpNext = memo(function DeckUpNext() {
  const t = useT();
  const target = useSlice(
    'player.queue',
    (queue): NextTarget => {
      if (!queue || queue.tracks.length === 0 || queue.index === null) {
        return { urn: null, isLoop: false };
      }
      if (queue.repeat === 'one') {
        return { urn: queue.tracks[queue.index] ?? null, isLoop: true };
      }
      const nextIndex = queue.index + 1;
      if (nextIndex < queue.tracks.length) {
        return { urn: queue.tracks[nextIndex] ?? null, isLoop: false };
      }
      if (queue.repeat === 'all' && queue.tracks.length > 0) {
        return { urn: queue.tracks[0] ?? null, isLoop: false };
      }
      return { urn: null, isLoop: false };
    },
    sameTarget,
  );

  if (!target.urn) {
    return (
      <div className="dk-upnext is-empty" data-ui="tray-up-next">
        <span className="dk-upnext-text">
          <span className="dk-upnext-kicker">{t('upNext')}</span>
          <span className="dk-upnext-name">{t('queueEmpty')}</span>
        </span>
      </div>
    );
  }

  return <DeckUpNextRow urn={target.urn} isLoop={target.isLoop} />;
});
