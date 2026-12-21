import { memo, type ReactNode, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type {
  ClusterId,
  TrackNeighborCardItem,
  TrackSimilarCardItem,
  TrackSimilarClusterView,
} from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { RowLikeLeaf } from '../library/RowLikeLeaf';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import {
  AudioLinesIcon,
  Card,
  CardArtistBadge,
  CompassIcon,
  DiscIcon,
  HeadphonesIcon,
  imageProxyUrl,
  PauseIcon,
  PlayIcon,
  Shelf,
  Skeleton,
  TrackRating,
} from '../ui';
import './TrackSimilar.css';

type ClusterMeta = {
  title: MessageKey;
  desc: MessageKey;
  icon: ReactNode;
};

function clusterMeta(id: ClusterId): ClusterMeta {
  switch (id) {
    case 'wave':
      return {
        title: 'trClusterWave',
        desc: 'trClusterWaveDesc',
        icon: <AudioLinesIcon size={14} />,
      };
    case 'same_artist':
      return {
        title: 'trClusterSameArtist',
        desc: 'trClusterSameArtistDesc',
        icon: <DiscIcon size={14} />,
      };
    case 'same_vibe':
      return {
        title: 'trClusterSameVibe',
        desc: 'trClusterSameVibeDesc',
        icon: <AudioLinesIcon size={14} />,
      };
    case 'featured_with':
      return {
        title: 'trClusterFeaturedWith',
        desc: 'trClusterFeaturedWithDesc',
        icon: <CompassIcon size={14} />,
      };
    default:
      return {
        title: 'trClusterFansAlso',
        desc: 'trClusterFansAlsoDesc',
        icon: <HeadphonesIcon size={14} />,
      };
  }
}

const SimilarTrackCard = memo(function SimilarTrackCard({
  clusterId,
  item,
}: {
  clusterId: ClusterId;
  item: TrackSimilarCardItem;
}) {
  const isCurrent = useSlice('player.now', (n) => n?.track === item.urn);
  const isPlaying = useSlice('player.now', (n) => n?.track === item.urn && n.playing);

  const onPlay = useCallback(() => {
    void rpc('ui.track_play_similar_item', { cluster: clusterId, urn: item.urn }).catch(() => {});
  }, [clusterId, item.urn]);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  const onSubtitleClick = useCallback(() => {
    if (item.artist_target) navigate(item.artist_target);
  }, [item.artist_target]);

  const onEnter = useCallback(() => {
    void rpc('ui.track_hover', { urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.track_hover', { urn: null }).catch(() => {});
  }, []);

  return (
    <Card
      size="md"
      width={168}
      cover={imageProxyUrl(item.artwork_url, 't200x200')}
      title={item.title}
      subtitle={item.artist}
      active={isCurrent}
      playing={isPlaying}
      onOpen={onPlay}
      onTitleClick={onTitleClick}
      onSubtitleClick={item.artist_target ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'track' })}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      topLeft={<TrackRating rating={item.rating} hasVideo={item.has_video} />}
      action={<RowLikeLeaf urn={item.urn} />}
    />
  );
});

const NeighborArtistCard = memo(function NeighborArtistCard({
  clusterId,
  item,
}: {
  clusterId: ClusterId;
  item: TrackNeighborCardItem;
}) {
  const isCurrent = useSlice('player.now', (n) => n?.track === item.track_urn);
  const isPlaying = useSlice('player.now', (n) => n?.track === item.track_urn && n.playing);

  const onPlay = useCallback(() => {
    void rpc('ui.track_play_similar_item', { cluster: clusterId, urn: item.track_urn }).catch(
      () => {},
    );
  }, [clusterId, item.track_urn]);

  const onEnter = useCallback(() => {
    void rpc('ui.track_hover', { urn: item.track_urn }).catch(() => {});
  }, [item.track_urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.track_hover', { urn: null }).catch(() => {});
  }, []);

  const onOpenArtist = useCallback(() => {
    navigate(`/artist/${encodeURIComponent(item.artist_id)}`);
  }, [item.artist_id]);

  return (
    <Card
      size="md"
      width={168}
      cover={imageProxyUrl(item.artwork_url ?? item.avatar_url, 't300x300')}
      title={item.track_title || item.artist_name}
      subtitle={item.artist_name}
      active={isCurrent}
      playing={isPlaying}
      onOpen={onPlay}
      onTitleClick={() => navigate(`/track/${encodeURIComponent(item.track_urn)}`)}
      onSubtitleClick={onOpenArtist}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.track_urn, surface: 'track' })}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      action={<RowLikeLeaf urn={item.track_urn} />}
      mediaBadge={
        <CardArtistBadge src={item.avatar_url} name={item.artist_name} onClick={onOpenArtist} />
      }
    />
  );
});

const SimilarClusterRow = memo(function SimilarClusterRow({
  cluster,
}: {
  cluster: TrackSimilarClusterView;
}) {
  const t = useT();
  const meta = clusterMeta(cluster.id);
  const hasNeighbors = cluster.id === 'featured_with' && cluster.neighbors.length > 0;

  return (
    <div className="tr-cluster">
      <div className="tr-cluster__head">
        <span className="tr-cluster__icon">{meta.icon}</span>
        <div className="tr-cluster__titles">
          <h3>{t(meta.title)}</h3>
          <p>{t(meta.desc)}</p>
        </div>
      </div>
      <Shelf itemWidth={168} gap={14} prevLabel={t('back')} nextLabel={t('open')}>
        {hasNeighbors
          ? cluster.neighbors.map((n) => (
              <NeighborArtistCard key={n.artist_id} clusterId={cluster.id} item={n} />
            ))
          : cluster.tracks.map((tr) => (
              <SimilarTrackCard key={tr.urn} clusterId={cluster.id} item={tr} />
            ))}
      </Shelf>
    </div>
  );
});

export const TrackSimilarSection = memo(function TrackSimilarSection() {
  const t = useT();
  const similar = useSlice('ui.track_similar', (v) => v);
  if (!similar?.urn) return null;

  return (
    <section className="tr-similar">
      <div className="tr-similar__head">
        <div className="tr-similar__badge">
          <AudioLinesIcon size={18} />
        </div>
        <div className="tr-similar__title">
          <div className="tr-similar__title-row">
            <h2>{t('trSimilarTitle')}</h2>
            <span className="tr-similar__ai">AI</span>
          </div>
          <p>{t('trSimilarDesc')}</p>
        </div>
        <button
          type="button"
          disabled={!similar.can_play_wave || similar.loading}
          onClick={() => void rpc('ui.track_play_similar_wave').catch(() => {})}
          className="tr-similar__play"
        >
          <span className="tr-similar__play-well">
            {similar.wave_playing ? <PauseIcon size={12} /> : <PlayIcon size={12} />}
          </span>
          <span>{similar.wave_playing ? t('trPause') : t('trSimilarPlayAll')}</span>
        </button>
      </div>

      <div className="tr-similar__body">
        {similar.loading ? (
          <div className="tr-similar__skel">
            <Skeleton height={180} radius={16} />
            <Skeleton height={180} radius={16} />
            <Skeleton height={180} radius={16} />
            <Skeleton height={180} radius={16} />
          </div>
        ) : similar.clusters.length === 0 ? (
          <div className="tr-similar__empty">
            <strong>{t('trSimilarEmpty')}</strong>
            <span>{t('trSimilarEmptyDesc')}</span>
          </div>
        ) : (
          <div className="tr-similar__rows">
            {similar.clusters.map((cluster) => (
              <SimilarClusterRow key={cluster.id} cluster={cluster} />
            ))}
          </div>
        )}
      </div>
    </section>
  );
});
