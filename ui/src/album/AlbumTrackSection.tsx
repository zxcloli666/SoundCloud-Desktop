import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../core';
import type { AlbumTrackEntry } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  ClockIcon,
  CollectionTrackList,
  DiscIcon,
  Empty,
  formatDurationLong,
  formatTime,
  ListMusicIcon,
  MusicNoteIcon,
} from '../ui';
import { TrackRowColumns } from '../ui/CollectionTrackParts';
import { CollectionTrackRow } from '../ui/CollectionTrackRow';

const InterleavedWantedRow = memo(function InterleavedWantedRow({
  entry,
}: {
  entry: AlbumTrackEntry;
}) {
  return (
    <div className="ui-crow is-wanted">
      <span className="ui-crow__idx ui-crow__idx--static">
        <span className="ui-crow__num">{entry.position}</span>
      </span>
      <span className="ui-crow__art ui-crow__art--static">
        <span className="ui-crow__fallback" aria-hidden="true">
          <MusicNoteIcon size={14} />
        </span>
      </span>
      <div className="ui-crow__info">
        <span className="ui-crow__title ui-crow__title--static">{entry.item.title}</span>
        <span className="ui-crow__artist ui-crow__artist--static">{entry.item.artist}</span>
      </div>
      <span className="ui-crow__dur">
        {entry.item.duration_ms > 0 ? formatTime(entry.item.duration_ms / 1000) : '-'}
      </span>
    </div>
  );
});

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

  if (view.ordered.length > 0 && view.wanted.length > 0) {
    return (
      <div data-ui="album-tracks">
        <section className="ui-clist">
          <div className="ui-clist__head">
            <span className="ui-clist__title">
              <ListMusicIcon size={12} />
              <span>{t('albTracks')}</span>
              <span className="ui-clist__count">{countLabel}</span>
            </span>
            <div className="ui-clist__right">
              <span className="ui-clist__clock" aria-hidden="true">
                <ClockIcon size={12} />
              </span>
            </div>
          </div>

          <TrackRowColumns wideActs removable={false} />
          <div className="ui-clist__wanted-rows">
            {view.ordered.map((entry) =>
              entry.play_index !== null ? (
                <CollectionTrackRow
                  key={entry.item.key}
                  item={entry.item}
                  index={entry.play_index}
                  selectionKey={view.selection_key}
                  showAddToPlaylist
                  onPlay={onPlay}
                  onHover={onHover}
                />
              ) : (
                <InterleavedWantedRow key={entry.item.key} entry={entry} />
              ),
            )}
          </div>

          {footer && <div className="ui-clist__foot">{footer}</div>}
        </section>
      </div>
    );
  }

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
