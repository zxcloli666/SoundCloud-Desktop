import { type MouseEvent, memo, type RefObject, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { imageProxyUrl, Marquee, MusicNoteIcon, PauseIcon, PlayIcon, SafeImg } from '../ui';
import { HeroProgress } from './HeroProgress';

const HeroLikeLeaf = memo(function HeroLikeLeaf({ urn }: { urn: string }) {
  const liked = useSlice('ui.player_reactions', (r) => Boolean(r?.urn === urn && r.liked));
  const superliked = useSlice('ui.player_reactions', (r) =>
    Boolean(r?.urn === urn && r.superliked),
  );
  return <RowLikeLeaf urn={urn} fixedLiked={liked} fixedSuperliked={superliked} />;
});

export const QueueHero = memo(function QueueHero({
  sentinelRef,
}: {
  sentinelRef: RefObject<HTMLDivElement | null>;
}) {
  const t = useT();
  const track = useSlice('ui.player_track', (v) => v ?? null);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing));
  const urn = track?.urn ?? null;

  const onContextMenu = useCallback(
    (event: MouseEvent) => {
      if (!urn) return;
      openTrackMenu(event, { urn, surface: 'queue' });
    },
    [urn],
  );

  if (!track || !urn) return null;

  const cover = imageProxyUrl(track.cover_raw, 't500x500');
  const title = track.title || t('nothingPlaying');
  const trackTo = track.is_local ? '/offline' : `/track/${encodeURIComponent(urn)}`;
  const artistTo = track.primary_artist_id
    ? `/artist/${encodeURIComponent(track.primary_artist_id)}`
    : track.user_urn
      ? `/user/${encodeURIComponent(track.user_urn)}`
      : null;

  return (
    <section data-ui="queue-hero" className="q-hero" onContextMenu={onContextMenu}>
      <div className="q-hero__art">
        {cover ? (
          <div
            aria-hidden="true"
            data-live={playing ? 'true' : undefined}
            data-paused={!playing ? 'true' : undefined}
            className="q-hero__shine"
          >
            <SafeImg src={cover} alt="" decoding="async" />
          </div>
        ) : (
          <div
            aria-hidden="true"
            data-live={playing ? 'true' : undefined}
            className="q-hero__glow"
          />
        )}

        <button
          type="button"
          data-ui="artwork"
          data-paused={!playing ? 'true' : undefined}
          aria-label={playing ? t('pause') : t('play')}
          onClick={() => void rpc('player.toggle').catch(() => {})}
          className="q-hero__cover"
        >
          <SafeImg
            src={cover}
            alt=""
            decoding="async"
            draggable={false}
            fallback={
              <span className="q-hero__fb">
                <MusicNoteIcon size={48} />
              </span>
            }
          />
          <span data-scheme="dark" className="q-hero__ov">
            <span className="q-hero__disc">
              {playing ? <PauseIcon size={22} /> : <PlayIcon size={22} />}
            </span>
          </span>
        </button>
      </div>

      <div className="q-hero__meta">
        <div className="q-hero__text">
          <button
            type="button"
            data-ui="track-title"
            className="q-hero__name"
            onClick={() => navigate(trackTo)}
          >
            <Marquee label={title}>{title}</Marquee>
          </button>
          {track.artist &&
            (artistTo ? (
              <button
                type="button"
                data-ui="artist-name"
                className="q-hero__artist is-link"
                onClick={() => navigate(artistTo)}
              >
                {track.artist}
              </button>
            ) : (
              <span data-ui="artist-name" className="q-hero__artist">
                {track.artist}
              </span>
            ))}
        </div>
        {!track.is_local && (
          <span className="q-hero__like">
            <HeroLikeLeaf urn={urn} />
          </span>
        )}
      </div>

      <div className="q-hero__prog">
        <HeroProgress />
      </div>

      <div ref={sentinelRef} className="q-hero__sentinel" aria-hidden="true" />
    </section>
  );
});
