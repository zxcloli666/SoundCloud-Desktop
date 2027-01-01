import { type MouseEvent, memo, type ReactNode, useCallback } from 'react';
import { useMobileUi, useSlice } from '../core';
import type { TrackMenuSurface } from '../core/gen/rpc';
import { useT } from '../i18n';
import { openTrackMenu, RowMenuButton } from '../menu';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import { DownloadedMark } from './DownloadedMark';
import { MusicNoteIcon, PauseIcon, PlayIcon } from './Icons';
import { imageProxyUrl } from './media';
import { SafeImg } from './SafeImg';
import './TrackActivityRow.css';

export type TrackActivityRowProps = {
  urn: string;
  title: string;
  coverRaw: string | null;
  selectionKey?: SelectionKey | null;
  menuSurface?: TrackMenuSurface;
  artist?: string;
  artistUrn?: string | null;
  artistRoute?: string | null;
  subtitle?: ReactNode;
  muted?: boolean;
  showMenu?: boolean;
  showDownloaded?: boolean;
  playLabel?: string | ((playing: boolean) => string);
  renderOverlay?: (playing: boolean) => ReactNode;
  onPlay: () => void;
  onTitleClick?: () => void;
  onContextMenu?: (event: MouseEvent) => void;
  children?: ReactNode;
};

export const TrackActivityRow = memo(function TrackActivityRow({
  urn,
  title,
  coverRaw,
  selectionKey,
  menuSurface = 'library',
  artist,
  artistUrn,
  artistRoute,
  subtitle,
  muted = false,
  showMenu = true,
  showDownloaded = true,
  playLabel,
  renderOverlay,
  onPlay,
  onTitleClick,
  onContextMenu,
  children,
}: TrackActivityRowProps) {
  const t = useT();
  const mobile = useMobileUi();
  const playState = useSlice('player.now', (n) => (n?.track !== urn ? 0 : n.playing ? 2 : 1));
  const select = useRowSelect(selectionKey, urn);
  const active = playState > 0;
  const playing = playState === 2;
  const cover = imageProxyUrl(coverRaw, 't200x200');
  const resolvedLabel =
    typeof playLabel === 'function'
      ? playLabel(playing)
      : (playLabel ?? (playing ? t('pause') : t('play')));

  const handleTitle = useCallback(() => {
    if (onTitleClick) onTitleClick();
    else if (mobile) onPlay();
    else navigate(`/track/${encodeURIComponent(urn)}`);
  }, [mobile, onPlay, onTitleClick, urn]);

  const handleArtist = useCallback(() => {
    const route = artistRoute ?? (artistUrn ? `/user/${encodeURIComponent(artistUrn)}` : null);
    if (route) navigate(route);
  }, [artistRoute, artistUrn]);

  const handleContextMenu = useCallback(
    (event: MouseEvent) => {
      if (onContextMenu) {
        onContextMenu(event);
        return;
      }
      openTrackMenu(event, { urn, surface: menuSurface, selectionKey });
    },
    [menuSurface, onContextMenu, selectionKey, urn],
  );

  const cls = ['lib-hrow', active && 'is-active', muted && 'is-muted'].filter(Boolean).join(' ');

  return (
    <div
      data-ui="track-row"
      data-picked={select['data-picked']}
      onClickCapture={select.onClickCapture}
      onContextMenu={mobile ? undefined : handleContextMenu}
      className={cls}
    >
      <button
        type="button"
        onClick={onPlay}
        data-ui="artwork"
        aria-label={resolvedLabel}
        className="lib-hrow__art"
      >
        <SafeImg
          src={cover}
          alt=""
          loading="lazy"
          decoding="async"
          draggable={false}
          className="lib-hrow__img"
          fallback={
            <span className="lib-hrow__fallback" aria-hidden="true">
              <MusicNoteIcon size={14} />
            </span>
          }
        />
        <span data-scheme="dark" className={playing ? 'lib-hrow__ov is-playing' : 'lib-hrow__ov'}>
          {renderOverlay ? (
            renderOverlay(playing)
          ) : playing ? (
            <PauseIcon size={13} />
          ) : (
            <PlayIcon size={13} />
          )}
        </span>
      </button>

      <div className="lib-hrow__info">
        <div className="lib-hrow__head">
          <button
            type="button"
            data-ui="track-title"
            onClick={handleTitle}
            className="lib-hrow__title"
          >
            {title}
          </button>
          {showDownloaded && <DownloadedMark urn={urn} className="lib-hrow__dl" />}
        </div>
        {subtitle ? (
          subtitle
        ) : artist ? (
          <button
            type="button"
            data-ui="artist-name"
            onClick={handleArtist}
            className="lib-hrow__artist"
          >
            {artist}
          </button>
        ) : null}
      </div>

      {children}

      {mobile && showMenu && (
        <RowMenuButton
          className="lib-hrow__more"
          urn={urn}
          surface={menuSurface}
          selectionKey={selectionKey}
        />
      )}
    </div>
  );
});
