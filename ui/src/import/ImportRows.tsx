import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ImportRow, Track } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { CheckIcon, CopyIcon, VirtualList } from '../ui';
import { ImportFinder } from './ImportFinder';
import { ImportRowLeaf, WaitingRow } from './ImportRowLeaf';
import './ImportRows.css';

const ROW_HEIGHT = 56;
const SKELETON_ROWS = 3;
const EMPTY_POSITIONS: number[] = [];

type Filter = 'all' | 'missed';
type CountsSnap = { rowCount: number; missedCount: number };
type ListSizeSnap = { rowCount: number; total: number };

const sameCounts = (a: CountsSnap, b: CountsSnap) =>
  a.rowCount === b.rowCount && a.missedCount === b.missedCount;

const sameSize = (a: ListSizeSnap, b: ListSizeSnap) =>
  a.rowCount === b.rowCount && a.total === b.total;

const ImportRowsHeader = memo(function ImportRowsHeader({
  filter,
  onFilter,
}: {
  filter: Filter;
  onFilter: (next: Filter) => void;
}) {
  const t = useT();
  const counts = useSlice(
    'import.state',
    (s): CountsSnap => ({ rowCount: s?.row_count ?? 0, missedCount: s?.missed_count ?? 0 }),
    sameCounts,
  );
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | null>(null);

  useEffect(
    () => () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    },
    [],
  );

  const copyMissed = () => {
    void rpc('import.missed_text')
      .then((text) => navigator.clipboard.writeText(text))
      .then(() => {
        setCopied(true);
        if (timerRef.current !== null) window.clearTimeout(timerRef.current);
        timerRef.current = window.setTimeout(() => setCopied(false), 2000);
      })
      .catch(() => {});
  };

  return (
    <ProfileScope id="import-rows-header">
      <div className="imp-rows__head">
        <div role="tablist" className="imp-seg">
          {(['all', 'missed'] as const).map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={filter === id}
              onClick={() => onFilter(id)}
              className={filter === id ? 'imp-seg__opt is-on' : 'imp-seg__opt'}
            >
              <span>{t(id === 'all' ? 'impFilterAll' : 'impFilterMissed')}</span>
              <span
                className={`imp-mono${id === 'missed' && counts.missedCount > 0 ? ' is-bad' : ''}`}
              >
                {id === 'all' ? counts.rowCount : counts.missedCount}
              </span>
            </button>
          ))}
        </div>
        {counts.missedCount > 0 && (
          <button
            type="button"
            onClick={copyMissed}
            className={copied ? 'imp-copy is-done' : 'imp-copy'}
          >
            {copied ? <CheckIcon size={12} /> : <CopyIcon size={12} />}
            <span>{t(copied ? 'impCopied' : 'impCopyMissed')}</span>
          </button>
        )}
      </div>
    </ProfileScope>
  );
});

const ImportRowsList = memo(function ImportRowsList({
  filter,
  editable,
  onOpen,
}: {
  filter: Filter;
  editable: boolean;
  onOpen: (row: ImportRow) => void;
}) {
  const t = useT();
  const size = useSlice(
    'import.state',
    (s): ListSizeSnap => ({
      rowCount: s?.row_count ?? 0,
      total: s?.progress?.total ?? 0,
    }),
    sameSize,
  );
  const missedPositions = useSlice('import.missed', (list) => list ?? EMPTY_POSITIONS);

  const items = useMemo<ReadonlyArray<number>>(() => {
    const waiting = editable ? 0 : Math.max(0, Math.min(SKELETON_ROWS, size.total - size.rowCount));
    if (filter === 'missed') {
      if (waiting === 0) return missedPositions;
      const out = missedPositions.slice();
      for (let i = 0; i < waiting; i++) out.push(-1 - i);
      return out;
    }
    const total = size.rowCount + waiting;
    const out = new Array<number>(total);
    for (let i = 0; i < size.rowCount; i++) out[i] = i;
    for (let i = 0; i < waiting; i++) out[size.rowCount + i] = -1 - i;
    return out;
  }, [filter, editable, size.rowCount, size.total, missedPositions]);

  const getKey = useCallback((pos: number) => (pos < 0 ? `wait-${pos}` : `row-${pos}`), []);

  const renderRow = useCallback(
    (pos: number) =>
      pos < 0 ? (
        <WaitingRow />
      ) : (
        <ImportRowLeaf position={pos} editable={editable} onOpen={onOpen} />
      ),
    [editable, onOpen],
  );

  if (items.length === 0 && filter === 'missed') {
    return (
      <div className="imp-rows__box">
        <p className="imp-rows__empty">{t('impNoMissed')}</p>
      </div>
    );
  }

  return (
    <ProfileScope id="import-virtual-window">
      <VirtualList
        items={items}
        rowHeight={ROW_HEIGHT}
        overscan={8}
        height={editable ? 224 : 300}
        getKey={getKey}
        renderRow={renderRow}
        className="imp-rows__box"
      />
    </ProfileScope>
  );
});

export const ImportRows = memo(function ImportRows({ editable }: { editable: boolean }) {
  const [filter, setFilter] = useState<Filter>('all');
  const [editing, setEditing] = useState<ImportRow | null>(null);

  const onOpen = useCallback((row: ImportRow) => {
    setEditing(row);
  }, []);

  const onPick = useCallback((track: Track) => {
    setEditing((curr) => {
      if (curr) {
        void rpc('import.set_match', {
          position: curr.position,
          track_urn: track.urn,
          track,
        }).catch(() => {});
      }
      return null;
    });
  }, []);

  const onRemove = useCallback(() => {
    setEditing((curr) => {
      if (curr) {
        void rpc('import.set_match', { position: curr.position }).catch(() => {});
      }
      return null;
    });
  }, []);

  const onClose = useCallback(() => {
    setEditing(null);
  }, []);

  return (
    <ProfileScope id="import-rows">
      <div className="imp-rows">
        <ImportRowsHeader filter={filter} onFilter={setFilter} />
        <div className="imp-rows__stage">
          <ImportRowsList filter={filter} editable={editable} onOpen={onOpen} />
          {editing && (
            <ImportFinder
              key={editing.position}
              row={editing}
              onPick={onPick}
              onRemove={onRemove}
              onClose={onClose}
            />
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
