import { type CSSProperties, type MouseEventHandler, memo, type ReactNode } from 'react';
import { Avatar } from './Avatar';
import { DownloadedMark } from './DownloadedMark';
import { MusicNoteIcon, PauseIcon, PlayIcon } from './Icons';
import { SafeImg } from './SafeImg';
import './Card.css';

export type CardSize = 'sm' | 'md' | 'lg';

export type CardArtistBadgeProps = {
  src?: string | null;
  name: string;
  size?: number;
  onClick?: () => void;
};

export const CardArtistBadge = memo(function CardArtistBadge({
  src,
  name,
  size = 44,
  onClick,
}: CardArtistBadgeProps) {
  return (
    <button
      type="button"
      className="ui-card__artist"
      title={name}
      aria-label={name}
      onClick={(e) => {
        e.stopPropagation();
        onClick?.();
      }}
    >
      <Avatar src={src} alt={name} size={size} className="ui-card__artist-img" />
    </button>
  );
});

export type CardProps = {
  scrollKey?: string;
  size?: CardSize;
  width?: number;
  cover: string | null;
  title: string;
  subtitle?: ReactNode;
  meta?: ReactNode;
  round?: boolean;
  active?: boolean;
  playing?: boolean;
  dimmed?: boolean;
  glow?: boolean;
  coverLabel?: string;
  dataUi?: 'shelf-card' | 'track-card' | 'playlist-card';
  onOpen?: () => void;
  onTitleClick?: () => void;
  onSubtitleClick?: () => void;
  onContextMenu?: MouseEventHandler<HTMLDivElement>;
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
  topLeft?: ReactNode;
  topRight?: ReactNode;
  bottomLeft?: ReactNode;
  bottomRight?: ReactNode;
  mediaBadge?: ReactNode;
  downloadedUrn?: string | null;
  action?: ReactNode;
  footerLeft?: ReactNode;
  footerRight?: ReactNode;
  showPlayOverlay?: boolean;
  className?: string;
};

export const Card = memo(function Card({
  scrollKey,
  size = 'md',
  width,
  cover,
  title,
  subtitle,
  meta,
  round = false,
  active = false,
  playing = false,
  dimmed = false,
  glow = false,
  coverLabel,
  dataUi = 'track-card',
  onOpen,
  onTitleClick,
  onSubtitleClick,
  onContextMenu,
  onMouseEnter,
  onMouseLeave,
  topLeft,
  topRight,
  bottomLeft,
  bottomRight,
  mediaBadge,
  downloadedUrn,
  action,
  footerLeft,
  footerRight,
  showPlayOverlay = true,
  className,
}: CardProps) {
  const style: CSSProperties | undefined = width ? { width: `${width}px` } : undefined;
  const rootCls = [
    'ui-card',
    `ui-card--${size}`,
    round && 'is-round',
    active && 'is-active',
    playing && 'is-playing',
    dimmed && 'is-dimmed',
    glow && 'is-glow',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div
      data-ui={dataUi}
      data-scroll-key={scrollKey}
      data-active={active ? 'true' : undefined}
      style={style}
      className={rootCls}
      onContextMenu={onContextMenu}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
    >
      <div className="ui-card__media">
        <button
          type="button"
          data-ui="artwork"
          aria-label={coverLabel ?? title}
          onClick={onOpen}
          className="ui-card__cover"
        >
          <SafeImg
            src={cover}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            className="ui-card__img"
            fallback={
              <span className="ui-card__fallback" aria-hidden="true">
                <MusicNoteIcon size={size === 'sm' ? 20 : 28} />
              </span>
            }
          />
          {showPlayOverlay && (
            <span data-scheme="dark" className="ui-card__overlay">
              <span className="ui-card__play">
                {playing ? (
                  <PauseIcon size={size === 'sm' ? 14 : 18} />
                ) : (
                  <PlayIcon size={size === 'sm' ? 14 : 18} />
                )}
              </span>
            </span>
          )}
          {topLeft && <span className="ui-card__slot ui-card__slot--tl">{topLeft}</span>}
          {bottomLeft && <span className="ui-card__slot ui-card__slot--bl">{bottomLeft}</span>}
          {bottomRight && <span className="ui-card__slot ui-card__slot--br">{bottomRight}</span>}
        </button>
        {action && <span className="ui-card__action">{action}</span>}
        {topRight && <span className="ui-card__slot ui-card__slot--tr">{topRight}</span>}
        {(mediaBadge || downloadedUrn) && (
          <span className="ui-card__badge">
            {mediaBadge ?? <DownloadedMark urn={downloadedUrn} />}
          </span>
        )}
      </div>

      <div className="ui-card__foot">
        {footerLeft && <div className="ui-card__foot-left">{footerLeft}</div>}
        <div className="ui-card__text">
          {onTitleClick ? (
            <button
              type="button"
              data-ui="track-title"
              onClick={(e) => {
                e.stopPropagation();
                onTitleClick();
              }}
              className="ui-card__title ui-card__title--link"
            >
              {title}
            </button>
          ) : (
            <p data-ui="track-title" className="ui-card__title">
              {title}
            </p>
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
                className="ui-card__sub ui-card__sub--link"
              >
                {subtitle}
              </button>
            ) : (
              <p data-ui="artist-name" className="ui-card__sub">
                {subtitle}
              </p>
            ))}
          {meta && <p className="ui-card__meta">{meta}</p>}
        </div>
        {footerRight && <div className="ui-card__foot-right">{footerRight}</div>}
      </div>
    </div>
  );
});
