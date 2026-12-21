import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { CollectionTrackList, DiscIcon, Empty, formatDurationLong } from '../ui';

export const AlbumTrackSection = memo(function AlbumTrackSection() {
  const t = useT();
  const view = useSlice('ui.album_tracks', (s) => s);

  const onPlay = useCallback((index: number) => {
    void rpc('ui.album_play_track', { index }).catch(() => {});
  }, []);

  const onHover = useCallback((urn: string | null) => {
    void rpc('ui.album_hover', { urn: urn ?? undefined }).catch(() => {});
  }, []);

  if (!view) return null;

  const countLabel =
    view.wanted.length > 0
      ? `${view.available.length} / ${view.available.length + view.wanted.length}`
      : String(view.available.length);

  const footer =
    view.total_duration_ms > 0 ? (
      <div className="alb-tracks-foot">
        <span>
          {t('albTracksCount', { count: view.available.length })} ·{' '}
          {formatDurationLong(view.total_duration_ms)}
        </span>
      </div>
    ) : undefined;

  return (
    <div data-ui="album-tracks">
      <CollectionTrackList
        title={t('albTracks')}
        countLabel={countLabel}
        tracks={view.available}
        wanted={view.wanted}
        wantedLabel={t('albComingSoon')}
        selectionKey={view.selection_key}
        showAddToPlaylist
        onPlay={onPlay}
        onHover={onHover}
        footer={footer}
        empty={<Empty icon={<DiscIcon size={22} />} title={t('albNoTracks')} />}
      />
    </div>
  );
});
