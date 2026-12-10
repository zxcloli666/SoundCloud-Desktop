import { type MouseEventHandler, memo, type ReactNode } from 'react';
import { MusicNoteIcon, PauseIcon, PlayIcon } from './Icons';
import { SafeImg } from './SafeImg';
import './TrackRow.css';

export type TrackRowProps = {
  cover: string | null;
  title: string;
  subtitle?: string;
  duration?: string;
  round?: boolean;
  active?: boolean;
  playing?: boolean;
  framed?: boolean;
  badge?: ReactNode;
  trailing?: ReactNode;
  dataUi?: 'track-row' | 'wave-row' | 'up-next-row';
  onPlay: () => void;
  onContextMenu?: MouseEventHandler<HTMLButtonElement>;
  className?: string;
};

export const TrackRow = memo(function TrackRow({
  cover,
  title,
  subtitle,
  duration,
  round = false,
  active = false,
  playing = false,
  framed = false,
  badge,
  trailing,
  dataUi = 'track-row',
  onPlay,
  onContextMenu,
  className,
}: TrackRowProps) {
  const cls = [
    'ui-trow',
    active && 'is-active',
    playing && 'is-playing',
    framed && 'is-framed',
    round && 'is-round',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <button
      type="button"
      data-ui={dataUi}
      aria-current={active || undefined}
      onClick={onPlay}
      onContextMenu={onContextMenu}
      className={cls}
    >
      <span className="ui-trow__art" data-ui="artwork">
        <SafeImg
          src={cover}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          className="ui-trow__img"
          fallback={
            <span className="ui-trow__fallback" aria-hidden="true">
              <MusicNoteIcon size={16} />
            </span>
          }
        />
        <span data-scheme="dark" className="ui-trow__overlay">
          {playing ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
        </span>
      </span>

      <span className="ui-trow__info">
        <span data-ui="track-title" className="ui-trow__title">
          {title}
        </span>
        {subtitle && (
          <span data-ui="artist-name" className="ui-trow__sub">
            {subtitle}
          </span>
        )}
      </span>

      {badge && <span className="ui-trow__badge">{badge}</span>}
      {trailing && <span className="ui-trow__trailing">{trailing}</span>}
      {duration && <span className="ui-trow__dur">{duration}</span>}
    </button>
  );
});
