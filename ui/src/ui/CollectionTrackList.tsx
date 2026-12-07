import { memo, type ReactNode, useCallback, useRef } from 'react';
import type { CollectionTrackItem } from '../core/gen/rpc';
import type { SelectionKey } from '../selection';
import { CollectionTrackRow } from './CollectionTrackRow';
import { formatTime } from './clock';
import { ClockIcon, HeadphonesIcon, HeartIcon, ListMusicIcon, MusicNoteIcon } from './Icons';
import { ColumnHandle } from './TrackColumns';
import { VirtualList } from './VirtualList';
import './CollectionTrackList.css';

export type CollectionTrackListProps = {
  title: string;
  countLabel: string;
  headerRight?: ReactNode;
  tracks: ReadonlyArray<CollectionTrackItem>;
  wanted?: ReadonlyArray<CollectionTrackItem>;
  wantedLabel?: string;
  selectionKey?: SelectionKey | null;
  playlistUrn?: string | null;
  reorderable?: boolean;
  showGenreBar?: boolean;
  showAddToPlaylist?: boolean;
  onPlay: (index: number) => void;
  onHover?: (urn: string | null) => void;
  onMove?: (from: number, to: number) => void;
  onRemove?: (urn: string) => void;
  onNearEnd?: () => void;
  fetchingMore?: boolean;
  empty?: ReactNode;
  footer?: ReactNode;
};

const WantedTrackRow = memo(function WantedTrackRow({
  item,
  position,
}: {
  item: CollectionTrackItem;
  position: number;
}) {
  return (
    <div className="ui-crow is-wanted">
      <span className="ui-crow__idx ui-crow__idx--static">
        <span className="ui-crow__num">{position}</span>
      </span>
      <span className="ui-crow__art ui-crow__art--static">
        <span className="ui-crow__fallback" aria-hidden="true">
          <MusicNoteIcon size={14} />
        </span>
      </span>
      <div className="ui-crow__info">
        <span className="ui-crow__title ui-crow__title--static">{item.title}</span>
        <span className="ui-crow__artist ui-crow__artist--static">{item.artist}</span>
      </div>
      <span className="ui-crow__dur">
        {item.durationMs > 0 ? formatTime(item.durationMs / 1000) : '—'}
      </span>
    </div>
  );
});

export const CollectionTrackList = memo(function CollectionTrackList({
  title,
  countLabel,
  headerRight,
  tracks,
  wanted,
  wantedLabel,
  selectionKey,
  playlistUrn,
  reorderable = false,
  showGenreBar = false,
  showAddToPlaylist = false,
  onPlay,
  onHover,
  onMove,
  onRemove,
  onNearEnd,
  fetchingMore = false,
  empty,
  footer,
}: CollectionTrackListProps) {
  const dragFromRef = useRef<number | null>(null);

  const onDragStartIndex = useCallback((index: number) => {
    dragFromRef.current = index;
  }, []);

  const onDropAtIndex = useCallback(
    (targetIndex: number) => {
      const from = dragFromRef.current;
      dragFromRef.current = null;
      if (from === null || from === targetIndex) return;
      onMove?.(from, targetIndex);
    },
    [onMove],
  );

  const getKey = useCallback((item: CollectionTrackItem) => item.key, []);

  const renderRow = useCallback(
    (item: CollectionTrackItem, index: number) => (
      <CollectionTrackRow
        item={item}
        index={index}
        selectionKey={selectionKey}
        playlistUrn={playlistUrn}
        reorderable={reorderable}
        showGenreBar={showGenreBar}
        showAddToPlaylist={showAddToPlaylist}
        onPlay={onPlay}
        onHover={onHover}
        onRemove={onRemove}
        onDragStartIndex={reorderable ? onDragStartIndex : undefined}
        onDropAtIndex={reorderable ? onDropAtIndex : undefined}
      />
    ),
    [
      onDragStartIndex,
      onDropAtIndex,
      onHover,
      onPlay,
      onRemove,
      playlistUrn,
      reorderable,
      selectionKey,
      showAddToPlaylist,
      showGenreBar,
    ],
  );

  return (
    <section className="ui-clist">
      <div className="ui-clist__head">
        <span className="ui-clist__title">
          <ListMusicIcon size={12} />
          <span>{title}</span>
          <span className="ui-clist__count">{countLabel}</span>
        </span>
        <div className="ui-clist__right">
          {headerRight}
          <span className="ui-clist__clock" aria-hidden="true">
            <ClockIcon size={12} />
          </span>
        </div>
      </div>

      {tracks.length === 0 && (!wanted || wanted.length === 0) ? (
        empty
      ) : (
        <>
          {tracks.length > 0 && (
            <>
              <div data-ui="track-columns" className="ui-clist__cols">
                <span className="ui-clist__cols-grow" />
                <span className="ui-col-cell ui-clist__col-plays">
                  <ColumnHandle id="plays" />
                  <HeadphonesIcon size={12} />
                </span>
                <span className="ui-col-cell ui-clist__col-likes">
                  <ColumnHandle id="likes" />
                  <HeartIcon size={12} />
                </span>
                <span
                  className={
                    showAddToPlaylist ? 'ui-clist__col-acts is-wide' : 'ui-clist__col-acts'
                  }
                />
                <span className="ui-clist__col-dur">
                  <ClockIcon size={12} />
                </span>
                {onRemove && <span className="ui-clist__col-rm" />}
              </div>
              <VirtualList
                items={tracks}
                rowHeight={64}
                gap={2}
                overscan={10}
                initialCount={18}
                useMainScroll
                getKey={getKey}
                renderRow={renderRow}
                onNearEnd={onNearEnd}
                className="ui-clist__vlist"
              />
            </>
          )}

          {fetchingMore && (
            <div className="ui-clist__more">
              <span className="ui-save-spin" aria-hidden="true" />
            </div>
          )}

          {wanted && wanted.length > 0 && (
            <div className="ui-clist__wanted">
              <div className="ui-clist__wanted-head">
                <span className="ui-clist__wanted-pill">{wantedLabel}</span>
                <span className="ui-clist__wanted-count">{wanted.length}</span>
                <span className="ui-clist__wanted-line" />
              </div>
              <div className="ui-clist__wanted-rows">
                {wanted.map((item, i) => (
                  <WantedTrackRow key={item.key} item={item} position={tracks.length + i + 1} />
                ))}
              </div>
            </div>
          )}
        </>
      )}

      {footer && <div className="ui-clist__foot">{footer}</div>}
    </section>
  );
});
