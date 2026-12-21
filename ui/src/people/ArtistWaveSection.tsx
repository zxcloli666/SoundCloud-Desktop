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
  ChevronDownIcon,
  CompassIcon,
  DiscIcon,
  imageProxyUrl,
  PauseIcon,
  PlayIcon,
  Shelf,
  Skeleton,
  StarIcon,
  TrackRating,
} from '../ui';
import './ArtistWaveSection.css';

type ClusterMeta = { title: MessageKey; desc: MessageKey; icon: ReactNode };

function clusterMeta(id: ClusterId): ClusterMeta {
  switch (id) {
    case 'wave':
      return {
        title: 'artClusterWave',
        desc: 'artClusterWaveDesc',
        icon: <AudioLinesIcon size={14} />,
      };
    case 'essence':
      return {
        title: 'artClusterEssence',
        desc: 'artClusterEssenceDesc',
        icon: <DiscIcon size={14} />,
      };
    case 'vibe':
      return {
        title: 'artClusterVibe',
        desc: 'artClusterVibeDesc',
        icon: <AudioLinesIcon size={14} />,
      };
    case 'neighbors':
      return {
        title: 'artClusterNeighbors',
        desc: 'artClusterNeighborsDesc',
        icon: <CompassIcon size={14} />,
      };
    default:
      return {
        title: 'artClusterDeep',
        desc: 'artClusterDeepDesc',
        icon: <StarIcon size={14} />,
      };
  }
}

const ArtistWavePlayButton = memo(function ArtistWavePlayButton({ canPlay }: { canPlay: boolean }) {
  const t = useT();
  const wavePlaying = useSlice('ui.artist_play', (p) => p?.wave_playing ?? false);

  return (
    <button
      type="button"
      disabled={!canPlay}
      onClick={() => void rpc('ui.artist_play_wave').catch(() => {})}
      className="pp-act-primary"
    >
      <span className="pp-act-primary__ic">
        {wavePlaying ? <PauseIcon size={12} /> : <PlayIcon size={12} />}
      </span>
      <span>{wavePlaying ? t('artWavePause') : t('artWavePlay')}</span>
    </button>
  );
});

const WaveTrackCard = memo(function WaveTrackCard({
  clusterId,
  item,
}: {
  clusterId: ClusterId;
  item: TrackSimilarCardItem;
}) {
  const playState = useSlice('player.now', (n) => (n?.track !== item.urn ? 0 : n.playing ? 2 : 1));

  const onPlay = useCallback(() => {
    void rpc('ui.artist_play_wave_item', { cluster: clusterId, urn: item.urn }).catch(() => {});
  }, [clusterId, item.urn]);

  const onEnter = useCallback(() => {
    void rpc('ui.artist_hover', { urn: item.urn }).catch(() => {});
  }, [item.urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.artist_hover', { urn: null }).catch(() => {});
  }, []);

  const onTitleClick = useCallback(() => {
    navigate(`/track/${encodeURIComponent(item.urn)}`);
  }, [item.urn]);

  const onSubtitleClick = useCallback(() => {
    if (item.artist_target) navigate(item.artist_target);
  }, [item.artist_target]);

  return (
    <Card
      size="md"
      width={168}
      cover={imageProxyUrl(item.artwork_url, 't200x200')}
      title={item.title}
      subtitle={item.artist}
      active={playState > 0}
      playing={playState === 2}
      onOpen={onPlay}
      onTitleClick={onTitleClick}
      onSubtitleClick={item.artist_target ? onSubtitleClick : undefined}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.urn, surface: 'collection' })}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      topRight={<TrackRating rating={item.rating} hasVideo={item.has_video} />}
      action={
        <RowLikeLeaf urn={item.urn} initialLiked={item.liked} initialSuperliked={item.superliked} />
      }
    />
  );
});

const WaveNeighborCard = memo(function WaveNeighborCard({
  clusterId,
  item,
}: {
  clusterId: ClusterId;
  item: TrackNeighborCardItem;
}) {
  const playState = useSlice('player.now', (n) =>
    n?.track !== item.track_urn ? 0 : n.playing ? 2 : 1,
  );

  const onPlay = useCallback(() => {
    void rpc('ui.artist_play_wave_item', { cluster: clusterId, urn: item.track_urn }).catch(
      () => {},
    );
  }, [clusterId, item.track_urn]);

  const onEnter = useCallback(() => {
    void rpc('ui.artist_hover', { urn: item.track_urn }).catch(() => {});
  }, [item.track_urn]);

  const onLeave = useCallback(() => {
    void rpc('ui.artist_hover', { urn: null }).catch(() => {});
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
      active={playState > 0}
      playing={playState === 2}
      onOpen={onPlay}
      onTitleClick={() => navigate(`/track/${encodeURIComponent(item.track_urn)}`)}
      onSubtitleClick={onOpenArtist}
      onContextMenu={(e) => openTrackMenu(e, { urn: item.track_urn, surface: 'collection' })}
      onMouseEnter={onEnter}
      onMouseLeave={onLeave}
      action={<RowLikeLeaf urn={item.track_urn} />}
      mediaBadge={
        <CardArtistBadge src={item.avatar_url} name={item.artist_name} onClick={onOpenArtist} />
      }
    />
  );
});

const ArtistClusterRow = memo(function ArtistClusterRow({
  cluster,
}: {
  cluster: TrackSimilarClusterView;
}) {
  const t = useT();
  const meta = clusterMeta(cluster.id);
  const isNeighbors = cluster.id === 'neighbors' && cluster.neighbors.length > 0;

  return (
    <div className="art-cluster">
      <div className="art-cluster__head">
        <span className="art-cluster__icon">{meta.icon}</span>
        <div className="art-cluster__titles">
          <h3>{t(meta.title)}</h3>
          <p>{t(meta.desc)}</p>
        </div>
      </div>
      <Shelf itemWidth={168} gap={14} prevLabel={t('back')} nextLabel={t('open')}>
        {isNeighbors
          ? cluster.neighbors.map((n) => (
              <WaveNeighborCard key={n.artist_id} clusterId={cluster.id} item={n} />
            ))
          : cluster.tracks.map((tr) => (
              <WaveTrackCard key={tr.urn} clusterId={cluster.id} item={tr} />
            ))}
      </Shelf>
    </div>
  );
});

export const ArtistWaveSection = memo(function ArtistWaveSection() {
  const t = useT();
  const wave = useSlice('ui.artist_wave', (w) => w);
  const artistName = useSlice('ui.artist_hero', (h) => h?.name ?? '');
  if (!wave?.artist_id) return null;

  const canPlay = !wave.loading && wave.clusters.some((c) => c.tracks.length > 0);
  const name = artistName || wave.artist_name;

  return (
    <section data-ui="soundwave" className="art-wave">
      <div className="art-wave__head">
        <div className="art-wave__badge">
          <AudioLinesIcon size={18} />
        </div>
        <div className="art-wave__titles">
          <div className="art-wave__title-row">
            <h2>{t('artWaveTitle')}</h2>
            <span className="art-wave__ai">AI</span>
          </div>
          <p title={name}>{t('artWaveDesc', { name })}</p>
        </div>
        <ArtistWavePlayButton canPlay={canPlay} />
        <button
          type="button"
          onClick={() => void rpc('ui.artist_toggle_wave_collapsed').catch(() => {})}
          aria-expanded={!wave.collapsed}
          aria-label={wave.collapsed ? t('trShowMore') : t('trShowLess')}
          className="art-wave__toggle"
        >
          <span className={wave.collapsed ? 'art-wave__chev' : 'art-wave__chev is-open'}>
            <ChevronDownIcon size={14} />
          </span>
        </button>
      </div>

      {!wave.collapsed && (
        <div className="art-wave__body">
          {wave.loading ? (
            <div className="art-wave__skel">
              <Skeleton height={180} radius={16} />
              <Skeleton height={180} radius={16} />
              <Skeleton height={180} radius={16} />
              <Skeleton height={180} radius={16} />
            </div>
          ) : wave.clusters.length === 0 ? (
            <div className="art-wave__empty">
              <strong>{t('artWaveEmpty')}</strong>
              <span>{t('artWaveEmptyDesc')}</span>
            </div>
          ) : (
            <div className="art-wave__rows">
              {wave.clusters.map((c) => (
                <ArtistClusterRow key={c.id} cluster={c} />
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
});
