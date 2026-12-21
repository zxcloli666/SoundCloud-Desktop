import { memo } from 'react';
import { useSlice } from '../core';
import type { ImportRow } from '../core/gen/rpc';
import { useT } from '../i18n';
import { SearchIcon, Skeleton } from '../ui';
import { TrackCover } from './ImportFinder';

const CHUNK_SIZE = 100;

type RowTrackSnap = {
  title: string;
  artist: string;
  artworkUrl: string | null;
};

const sameTrackSnap = (a: RowTrackSnap | null, b: RowTrackSnap | null) =>
  a === b ||
  (Boolean(a && b) &&
    a!.title === b!.title &&
    a!.artist === b!.artist &&
    a!.artworkUrl === b!.artworkUrl);

const sameRow = (a: ImportRow | null, b: ImportRow | null) =>
  a === b ||
  (Boolean(a && b) &&
    a!.position === b!.position &&
    a!.artist === b!.artist &&
    a!.title === b!.title &&
    a!.finder_query === b!.finder_query &&
    a!.urn === b!.urn);

const ImportRowTrackLeaf = memo(function ImportRowTrackLeaf({ urn }: { urn: string }) {
  const track = useSlice(
    `track:${urn}`,
    (t): RowTrackSnap | null =>
      t
        ? {
            title: t.display?.title || t.title,
            artist: t.display?.artist_line || t.user.username,
            artworkUrl: t.artwork_url ?? t.user.avatar_url ?? null,
          }
        : null,
    sameTrackSnap,
  );

  return (
    <>
      <TrackCover artworkUrl={track?.artworkUrl} />
      <span className="imp-row__matched">
        {track ? (
          <>
            <span className="imp-row__mtitle">{track.title}</span>
            <span className="imp-row__martist">{track.artist}</span>
          </>
        ) : (
          <Skeleton width="75%" height={12} radius={6} />
        )}
      </span>
    </>
  );
});

export const WaitingRow = memo(function WaitingRow() {
  return (
    <div className="imp-wait-row">
      <div className="imp-wait-row__left">
        <Skeleton width="52%" height={12} radius={6} />
        <Skeleton width="34%" height={10} radius={6} />
      </div>
      <Skeleton width={36} height={36} radius={8} />
      <div className="imp-wait-row__right">
        <Skeleton width="100%" height={12} radius={6} />
        <Skeleton width="66%" height={10} radius={6} />
      </div>
    </div>
  );
});

export const ImportRowLeaf = memo(function ImportRowLeaf({
  position,
  editable,
  onOpen,
}: {
  position: number;
  editable: boolean;
  onOpen: (row: ImportRow) => void;
}) {
  const t = useT();
  const chunkIndex = Math.floor(position / CHUNK_SIZE);
  const offset = position % CHUNK_SIZE;
  const row = useSlice(
    `import_chunk:${chunkIndex}`,
    (chunk) => chunk?.rows[offset] ?? null,
    sameRow,
  );

  if (!row) return <WaitingRow />;
  const missed = !row.urn;

  return (
    <button
      type="button"
      disabled={!editable}
      onClick={() => onOpen(row)}
      className={`imp-row${missed ? ' is-missed' : ''}${editable ? ' is-edit' : ''}`}
    >
      <span className="imp-row__src">
        <span className="imp-row__title">{row.title}</span>
        <span className="imp-row__artist">{row.artist}</span>
      </span>
      {missed ? (
        <span className="imp-row__find">
          <SearchIcon size={12} />
          <span>{t('impFind')}</span>
        </span>
      ) : (
        row.urn && <ImportRowTrackLeaf urn={row.urn} />
      )}
    </button>
  );
});
