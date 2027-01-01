import { type KeyboardEvent, type MouseEventHandler, memo, type ReactNode } from 'react';
import { DownloadedMark } from './DownloadedMark';
import { MusicNoteIcon, PauseIcon, PlayIcon } from './Icons';
import { SafeImg } from './SafeImg';
import './TrackRow.css';

export type TrackRowProps = {
  urn?: string | null;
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
  onTitleClick?: () => void;
  onSubtitleClick?: () => void;
  onContextMenu?: MouseEventHandler<HTMLElement>;
  className?: string;
};

export const TrackRow = memo(function TrackRow({
  urn,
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
  onTitleClick,
  onSubtitleClick,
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

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onPlay();
    }
  };

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui={dataUi}
      aria-current={active || undefined}
      onClick={onPlay}
      onKeyDown={onKeyDown}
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
        {onTitleClick ? (
          <button
            type="button"
            data-ui={round ? 'artist-name' : 'track-title'}
            onClick={(e) => {
              e.stopPropagation();
              onTitleClick();
            }}
            className="ui-trow__title ui-trow__title--link"
          >
            {title}
          </button>
        ) : (
          <span data-ui="track-title" className="ui-trow__title">
            {title}
          </span>
        )}
        {subtitle &&
          (onSubtitleClick ? (
            <button
              type="button"
              data-ui="artist-name"
              onClick={(e) => {
                e.stopPropagation();
                onSubtitleClick();
              }}
              className="ui-trow__sub ui-trow__sub--link"
            >
              {subtitle}
            </button>
          ) : (
            <span data-ui="artist-name" className="ui-trow__sub">
              {subtitle}
            </span>
          ))}
      </span>

      <DownloadedMark urn={urn} className="ui-trow__dl" />
      {badge && <span className="ui-trow__badge">{badge}</span>}
      {trailing && <span className="ui-trow__trailing">{trailing}</span>}
      {duration && <span className="ui-trow__dur">{duration}</span>}
    </div>
  );
});
