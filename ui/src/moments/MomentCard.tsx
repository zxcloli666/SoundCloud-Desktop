import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { MomentCardView } from '../core/gen/rpc';
import { useT } from '../i18n';
import { navigate } from '../router';
import {
  AlertCircleIcon,
  HeadphonesIcon,
  HeartIcon,
  imageProxyUrl,
  LoaderIcon,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  PlaylistAddIcon,
  VideoLoadMark,
  VideoSlot,
} from '../ui';
import { MomentWave } from './MomentWave';
import './MomentCard.css';

const MomentLikeLeaf = memo(function MomentLikeLeaf({ urn }: { urn: string }) {
  const t = useT();
  const liked = useSlice(`reaction:${urn}`, (r) => r?.liked ?? false);
  return (
    <button
      type="button"
      data-ui="like-button"
      aria-label={liked ? t('unlike') : t('like')}
      title={liked ? t('unlike') : t('like')}
      className={liked ? 'mo-circle is-liked' : 'mo-circle'}
      onClick={() => void rpc('library.like', { urn, on: !liked }).catch(() => {})}
    >
      <HeartIcon size={17} filled={liked} />
    </button>
  );
});

const CoverOverlay = memo(function CoverOverlay({
  urn,
  loading,
  failed,
}: {
  urn: string;
  loading: boolean;
  failed: boolean;
}) {
  const t = useT();
  const playing = useSlice(
    'player.preview',
    (p) => p?.phase === 'playing' && p.kind === 'moment' && p.urn === urn,
  );
  const buffering = loading && !playing && !failed;
  return (
    <>
      <span
        data-scheme="dark"
        className={playing ? 'mo-cover__scrim is-playing' : 'mo-cover__scrim'}
      >
        {failed ? (
          <span className="mo-cover__failed">
            <AlertCircleIcon size={18} />
            <span>{t('moFailed')}</span>
          </span>
        ) : buffering ? (
          <span
            className="mo-cover__btn is-loading"
            role="status"
            aria-label={t('trLyricsLoading')}
          >
            <LoaderIcon size={28} className="mo-cover__spin" />
          </span>
        ) : (
          <span className={playing ? 'mo-cover__btn is-playing' : 'mo-cover__btn'}>
            {playing ? <PauseIcon size={28} /> : <PlayIcon size={28} />}
          </span>
        )}
      </span>
      {playing && (
        <span className="mo-eq" aria-hidden="true">
          <i style={{ animationDelay: '-0.3s' }} />
          <i style={{ animationDelay: '-0.7s' }} />
          <i style={{ animationDelay: '-0.1s' }} />
          <i style={{ animationDelay: '-0.5s' }} />
        </span>
      )}
    </>
  );
});

export const MomentCard = memo(function MomentCard({
  card,
  onToggle,
}: {
  card: MomentCardView;
  onToggle: () => void;
}) {
  const t = useT();
  const cover = imageProxyUrl(card.coverRaw, 't500x500');

  const onListenFull = useCallback(() => {
    void rpc('ui.moments_listen_full', { urn: card.urn })
      .then((ok) => {
        if (ok) navigate('/home');
      })
      .catch(() => {});
  }, [card.urn]);

  return (
    <article data-ui="moment-card" className="mo-card">
      <div className="mo-card__layout">
        <button type="button" className="mo-cover" aria-label={t('moPlay')} onClick={onToggle}>
          {cover ? (
            <img src={cover} alt="" decoding="async" draggable={false} className="mo-cover__img" />
          ) : (
            <span className="mo-cover__fb">
              <MusicNoteIcon size={44} />
            </span>
          )}
          <VideoSlot host="moments" active={card.hasVideo} />
          <CoverOverlay urn={card.urn} loading={card.loading} failed={card.failed} />
          <VideoLoadMark host="moments" className="mo-cover__vload" />
          {card.handed && (
            <span data-scheme="dark" className="mo-cover__handed">
              <HeadphonesIcon size={13} />
              {t('moInPlayer')}
            </span>
          )}
        </button>

        <div className="mo-info">
          <div className="mo-copy">
            <h2
              className="mo-title"
              onClick={() => navigate(`/track/${encodeURIComponent(card.urn)}`)}
            >
              {card.title}
            </h2>
            <button
              type="button"
              className="mo-artist"
              onClick={() =>
                card.artistUrn && navigate(`/user/${encodeURIComponent(card.artistUrn)}`)
              }
            >
              {card.artist}
            </button>
          </div>

          <MomentWave
            urn={card.urn}
            startMs={card.startMs}
            lengthMs={card.lengthMs}
            bars={card.waveformBars}
          />

          <div className="mo-actions">
            <MomentLikeLeaf urn={card.urn} />
            <button
              type="button"
              className="mo-circle"
              title={t('moAddToPlaylist')}
              aria-label={t('moAddToPlaylist')}
              onClick={() => void rpc('ui.open_playlist_picker', { urn: card.urn }).catch(() => {})}
            >
              <PlaylistAddIcon size={17} />
            </button>
            <button
              type="button"
              data-ui="moment-listen-full"
              className="mo-full-btn"
              onClick={onListenFull}
            >
              <HeadphonesIcon size={16} />
              <span>{card.handed ? t('moInPlayer') : t('moListenFull')}</span>
            </button>
          </div>
        </div>
      </div>
    </article>
  );
});
