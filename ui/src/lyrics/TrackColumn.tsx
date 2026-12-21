import { memo, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PlayerTrackView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { PlayerSeek } from '../player/PlayerSeek';
import { navigate } from '../router';
import {
  CoverFade,
  EyeIcon,
  imageProxyUrl,
  MicVocalIcon,
  SafeImg,
  useVideoOpaque,
  VideoLoadMark,
  VideoSlot,
} from '../ui';
import { LyricsAudioCard } from './LyricsAudioCard';
import { LyricsControls } from './LyricsControls';
import { MediaView } from './MediaView';
import './TrackColumn.css';

function sameTrack(a: PlayerTrackView | undefined, b: PlayerTrackView | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    a.urn === b.urn &&
    a.is_local === b.is_local &&
    a.title === b.title &&
    a.artist === b.artist &&
    a.cover_raw === b.cover_raw &&
    a.artist_route === b.artist_route &&
    a.has_video === b.has_video
  );
}

const TrackArtwork = memo(function TrackArtwork({
  coverRaw,
  title,
  artist,
  widthClass,
}: {
  coverRaw: string | null;
  title: string;
  artist: string;
  widthClass: string;
}) {
  const t = useT();
  const videoPlace = useSlice('settings.core', (s) => s?.video_place ?? 'cover');
  const coverOpacity = useSlice('settings.core', (s) => s?.video_cover_opacity ?? 1);
  const coverBoxOpacity = useSlice('ui.lyrics_panel', (p) => p?.cover_box_opacity ?? 1);
  const opaque = useVideoOpaque();

  const [view, setView] = useState<'art' | 'video' | null>(null);
  const [failedArt, setFailedArt] = useState<string | null>(null);
  const thumbRef = useRef<HTMLImageElement | null>(null);
  const fullRef = useRef<HTMLImageElement | null>(null);
  const prevRawRef = useRef<string | null>(null);

  const artwork500 = imageProxyUrl(coverRaw, 't500x500');
  const artwork200 = imageProxyUrl(coverRaw, 't200x200');
  const showArt = Boolean(artwork500 && failedArt !== artwork500);

  useEffect(() => {
    if (prevRawRef.current === coverRaw) return;
    const hadPrev = prevRawRef.current !== null;
    prevRawRef.current = coverRaw;
    setView(null);
    const thumb = thumbRef.current;
    const full = fullRef.current;
    const alreadyComplete = Boolean(full?.complete && full.naturalWidth > 0);
    if (full) full.classList.toggle('is-loaded', alreadyComplete);
    if (thumb) {
      thumb.classList.toggle('is-hidden', alreadyComplete);
      thumb.classList.remove('is-switching');
    }
    if (!alreadyComplete && hadPrev && artwork200 && artwork500 && artwork200 !== artwork500) {
      thumb?.classList.add('is-switching');
      const id = window.setTimeout(() => thumb?.classList.remove('is-switching'), 900);
      return () => window.clearTimeout(id);
    }
    return undefined;
  }, [coverRaw, artwork200, artwork500]);

  const inCover = videoPlace === 'cover';
  const videoOver = opaque === 'player-cover';
  const behind = opaque === 'player-background';
  const boxOpacity = behind ? coverBoxOpacity : 1;

  const onFullLoad = () => {
    fullRef.current?.classList.add('is-loaded');
    thumbRef.current?.classList.add('is-hidden');
    thumbRef.current?.classList.remove('is-switching');
  };

  return (
    <>
      <div className={`ly-art-wrap ${widthClass}`}>
        <div className="ly-art-box" style={{ opacity: boxOpacity }}>
          {showArt ? (
            <>
              <SafeImg
                ref={thumbRef}
                src={artwork200 || artwork500}
                alt=""
                decoding="async"
                draggable={false}
                className="ly-art__thumb"
              />
              <SafeImg
                ref={fullRef}
                src={artwork500}
                alt=""
                decoding="async"
                draggable={false}
                onLoad={onFullLoad}
                onError={() => setFailedArt(artwork500)}
                className="ly-art__full"
              />
              <VideoSlot host="player-cover" active={inCover} />
              <button
                type="button"
                data-scheme="dark"
                className={videoOver ? 'ly-art__open is-plain' : 'ly-art__open'}
                onClick={() => setView(videoOver ? 'video' : 'art')}
              >
                <span className="ly-art__open-inner">
                  <span className="ly-art__eye">
                    <EyeIcon size={22} />
                  </span>
                  <span className="ly-art__open-label">{t('lyViewArtwork')}</span>
                </span>
              </button>
            </>
          ) : (
            <>
              <div className="ly-art__fb" aria-hidden="true">
                <MicVocalIcon size={48} />
              </div>
              <VideoSlot host="player-cover" active={inCover} />
              {videoOver && (
                <button
                  type="button"
                  data-scheme="dark"
                  className="ly-art__open is-plain"
                  onClick={() => setView('video')}
                >
                  <span className="ly-art__open-inner">
                    <span className="ly-art__eye">
                      <EyeIcon size={22} />
                    </span>
                    <span className="ly-art__open-label">{t('lyViewArtwork')}</span>
                  </span>
                </button>
              )}
            </>
          )}
        </div>
        <VideoLoadMark host="player-cover" className="ly-art__vload" />
        {behind && (
          <CoverFade
            value={coverOpacity}
            onChange={(v) => void rpc('settings.patch', { video_cover_opacity: v }).catch(() => {})}
            label={t('lyVideoCoverOpacity')}
            dataUi="lyrics-cover-fade"
            className="ly-art__fade"
          />
        )}
      </div>

      {view === 'art' && showArt && (
        <MediaView title={title} subtitle={artist} onClose={() => setView(null)}>
          <SafeImg
            src={artwork500}
            alt={title}
            loading="eager"
            decoding="async"
            className="ly-media__img"
            fallback={
              <div className="ly-art__fb" aria-hidden="true">
                <MicVocalIcon size={48} />
              </div>
            }
          />
        </MediaView>
      )}
      {view === 'video' && (
        <MediaView wide title={title} subtitle={artist} onClose={() => setView(null)}>
          <VideoSlot host="player-view" active />
        </MediaView>
      )}
    </>
  );
});

export const TrackColumn = memo(function TrackColumn({ focus = false }: { focus?: boolean }) {
  const track = useSlice('ui.player_track', (v) => v, sameTrack);
  if (!track?.urn) return null;

  const widthClass = focus ? 'ly-col__w is-focus' : 'ly-col__w';
  const artistRoute = track.artist_route;

  return (
    <div className="ly-col">
      <TrackArtwork
        coverRaw={track.cover_raw}
        title={track.title}
        artist={track.artist}
        widthClass={widthClass}
      />

      <div className={`ly-meta ${widthClass}`}>
        <p className="ly-meta__title">{track.title}</p>
        {artistRoute ? (
          <button
            type="button"
            className="ly-meta__artist is-link"
            onClick={() => {
              void rpc('ui.set_lyrics_open', { open: false }).catch(() => {});
              navigate(artistRoute);
            }}
          >
            {track.artist}
          </button>
        ) : (
          <p className="ly-meta__artist">{track.artist}</p>
        )}
      </div>

      <div data-ui="progress" className={`ly-seek ${widthClass}`}>
        <PlayerSeek />
      </div>

      <LyricsControls urn={track.urn} isLocal={track.is_local} />

      <LyricsAudioCard widthClass={widthClass} />
    </div>
  );
});
