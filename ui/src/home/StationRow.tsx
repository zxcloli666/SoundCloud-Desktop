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
    case 'sameVibe':
      return 'homeStationSameVibe';
    case 'deepCuts':
      return 'homeStationDeepCuts';
    case 'adjacent':
      return 'homeStationAdjacent';
    case 'topArtists':
      return 'homeStationTopArtists';
    case 'freshDrops':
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

  const isArtist = Boolean(row.artistId);
  const cover = imageProxyUrl(row.coverRaw, 't200x200');
  const duration = row.durationMs > 0 ? formatTime(row.durationMs / 1000) : '';

  const onPlay = useCallback(() => {
    void rpc('ui.home_play_station_row', {
      station,
      urn: row.urn,
      artistId: row.artistId ?? undefined,
    }).catch(() => {});
  }, [station, row.urn, row.artistId]);

  const onOpenArtist = useCallback(() => {
    if (row.artistRoute) navigate(row.artistRoute);
  }, [row.artistRoute]);

  return (
    <li className="wv-item">
      <TrackRow
        dataUi="wave-row"
        cover={cover}
        title={row.title}
        subtitle={row.subtitle}
        duration={duration}
        round={isArtist}
        active={active}
        playing={playing}
        framed={framed}
        badge={<TrackRating rating={row.rating} hasVideo={row.hasVideo} />}
        onPlay={onPlay}
        onTitleClick={isArtist && row.artistRoute ? onOpenArtist : undefined}
        onSubtitleClick={!isArtist && row.artistRoute ? onOpenArtist : undefined}
        onContextMenu={
          isArtist ? undefined : (e) => openTrackMenu(e, { urn: row.urn, surface: 'home' })
        }
      />
    </li>
  );
});
