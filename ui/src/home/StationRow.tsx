import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { ClusterId, HomeWaveRow } from '../core/gen/rpc';
import type { MessageKey } from '../i18n';
import { openTrackMenu } from '../menu';
import { navigate } from '../router';
import { formatTime, imageProxyUrl, TrackRating, TrackRow } from '../ui';

export const DEFAULT_STATIONS: ClusterId[] = ['wave'];

export function stationLabelKey(id: ClusterId): MessageKey {
  switch (id) {
    case 'same_vibe':
      return 'homeStationSameVibe';
    case 'deep_cuts':
      return 'homeStationDeepCuts';
    case 'adjacent':
      return 'homeStationAdjacent';
    case 'top_artists':
      return 'homeStationTopArtists';
    case 'fresh_drops':
      return 'homeStationFreshDrops';
    case 'discover':
      return 'homeStationDiscover';
    default:
      return 'homeWaveTitle';
  }
}

export const StationTrackRow = memo(function StationTrackRow({
  station,
  row,
  framed,
}: {
  station: ClusterId;
  row: HomeWaveRow;
  framed: boolean;
}) {
  const active = useSlice('player.now', (n) => n?.track === row.urn);
  const playing = useSlice('player.now', (n) => Boolean(n?.playing && n.track === row.urn));

  const isArtist = Boolean(row.artist_id);
  const cover = imageProxyUrl(row.cover_raw, 't200x200');
  const duration = row.duration_ms > 0 ? formatTime(row.duration_ms / 1000) : '';

  const onPlay = useCallback(() => {
    void rpc('ui.home_play_station_row', {
      station,
      urn: row.urn,
      artist_id: row.artist_id ?? undefined,
    }).catch(() => {});
  }, [station, row.urn, row.artist_id]);

  const onOpenArtist = useCallback(() => {
    if (row.artist_route) navigate(row.artist_route);
  }, [row.artist_route]);

  return (
    <li className="wv-item">
      <TrackRow
        dataUi="wave-row"
        urn={row.urn}
        cover={cover}
        title={row.title}
        subtitle={row.subtitle}
        duration={duration}
        round={isArtist}
        active={active}
        playing={playing}
        framed={framed}
        badge={<TrackRating rating={row.rating} hasVideo={row.has_video} />}
        onPlay={onPlay}
        onTitleClick={isArtist && row.artist_route ? onOpenArtist : undefined}
        onSubtitleClick={!isArtist && row.artist_route ? onOpenArtist : undefined}
        onContextMenu={
          isArtist ? undefined : (e) => openTrackMenu(e, { urn: row.urn, surface: 'home' })
        }
      />
    </li>
  );
});
