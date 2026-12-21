import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackRelatedItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { openTrackMenu } from '../menu';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { type SelectionKey, useRowSelect } from '../selection';
import {
  Avatar,
  formatCount,
  formatTime,
  imageProxyUrl,
  MusicNoteIcon,
  PauseIcon,
  PlayIcon,
  SafeImg,
  TrackRating,
} from '../ui';
import './TrackSleeve.css';

const RelatedTrackRow = memo(function RelatedTrackRow({
  item,
  selectionKey,
}: {
  item: TrackRelatedItem;
  selectionKey?: SelectionKey | null;
}) {
  const isCurrent = useSlice('player.now', (n) => n?.track === item.urn);
  const isPlaying = useSlice('player.now', (n) => n?.track === item.urn && n.playing);
  const select = useRowSelect(selectionKey, item.urn);

  const onPlay = useCallback(() => {
    void rpc('ui.track_play_related', { urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onEnter = useCallback(() => {
    void rpc('ui.track_hover', { urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.track_hover', { urn: null }).catch(() => {});
  }, []);

  const cover = imageProxyUrl(item.artwork_url, 't200x200');
  const rowCls = isCurrent ? 'tr-rel-row is-active' : 'tr-rel-row';

  return (
    <div
      data-ui="track-row"
      data-active={isCurrent ? 'true' : undefined}
      data-picked={select['data-picked']}
      className={rowCls}
      onClickCapture={select.onClickCapture}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'track', selectionKey })}
    >
      <button
        type="button"
        data-ui="artwork"
        aria-label={item.title}
        onClick={onPlay}
        className="tr-rel-row__art"
      >
        <SafeImg
          src={cover}
          alt=""
          loading="lazy"
          decoding="async"
          fallback={<MusicNoteIcon size={16} />}
        />
        <span data-scheme="dark" className="tr-rel-row__ov">
          {isPlaying ? <PauseIcon size={13} /> : <PlayIcon size={13} />}
        </span>
      </button>

      <div className="tr-rel-row__info">
        <button
          type="button"
          data-ui="track-title"
          className="tr-rel-row__title"
          onClick={() => navigate(`/track/${encodeURIComponent(item.urn)}`)}
        >
          {item.title}
        </button>
        <div className="tr-rel-row__sub">
          {item.artist_target ? (
            <button
              type="button"
              data-ui="artist-name"
              className="tr-rel-row__artist tr-rel-row__artist--link"
              onClick={() => navigate(item.artist_target!)}
            >
              {item.artist}
            </button>
          ) : (
            <span data-ui="artist-name" className="tr-rel-row__artist">
              {item.artist}
            </span>
          )}
          <TrackRating rating={item.rating} hasVideo={item.has_video} />
        </div>
      </div>

      <div className="tr-rel-row__right">
        <RowLikeLeaf urn={item.urn} />
        <div className="tr-rel-row__meta">
          <span>{formatTime(item.duration_ms / 1000)}</span>
          {item.plays != null && (
            <span className="tr-rel-row__plays">{formatCount(item.plays)}</span>
          )}
        </div>
      </div>
    </div>
  );
});

export const TrackSleeveSection = memo(function TrackSleeveSection() {
  const t = useT();
  const sleeve = useSlice('ui.track_sleeve', (v) => v);
  if (!sleeve?.urn) return null;

  const uploader = sleeve.uploader;

  return (
    <aside className="tr-sleeve">
      {uploader && (
        <button
          type="button"
          onClick={() => navigate(`/user/${encodeURIComponent(uploader.urn)}`)}
          className="tr-uploader"
        >
          <Avatar
            src={imageProxyUrl(uploader.avatar_url, 't200x200')}
            alt={uploader.username}
            size={76}
          />
          <strong className="tr-uploader__name">
            <StyledNick userId={uploader.urn} name={uploader.username} compact />
          </strong>
          {(uploader.followers_count != null || uploader.track_count != null) && (
            <span className="tr-uploader__stats">
              {uploader.followers_count != null &&
                `${formatCount(uploader.followers_count)} ${t('userFollowers')}`}
              {uploader.followers_count != null && uploader.track_count != null && ' · '}
              {uploader.track_count != null &&
                `${formatCount(uploader.track_count)} ${t('userTracks')}`}
            </span>
          )}
        </button>
      )}

      {sleeve.favoriters.length > 0 && (
        <div className="tr-vibes">
          <h3 className="tr-kicker">{t('trWhoVibes')}</h3>
          <div className="tr-vibes__row">
            <div className="tr-vibes__stack">
              {sleeve.favoriters.map((u) => (
                <button
                  key={u.urn}
                  type="button"
                  title={u.username}
                  onClick={() => navigate(`/user/${encodeURIComponent(u.urn)}`)}
                  className="tr-vibes__av"
                >
                  <Avatar src={imageProxyUrl(u.avatar_url, 'small')} alt={u.username} size={34} />
                </button>
              ))}
            </div>
            {sleeve.favoriters_extra > 0 && (
              <span className="tr-vibes__extra">+{formatCount(sleeve.favoriters_extra)}</span>
            )}
          </div>
        </div>
      )}

      <div className="tr-related">
        <h3 className="tr-kicker tr-related__head">{t('trRelated')}</h3>
        {sleeve.related_loading ? (
          <div className="tr-related__empty">
            <span className="ui-save-spin" aria-hidden="true" />
          </div>
        ) : sleeve.related.length === 0 ? (
          <p className="tr-related__empty">{t('trRelatedEmpty')}</p>
        ) : (
          <div className="tr-related__list">
            {sleeve.related.map((item) => (
              <RelatedTrackRow key={item.urn} item={item} selectionKey={sleeve.selection_key} />
            ))}
          </div>
        )}
      </div>
    </aside>
  );
});
