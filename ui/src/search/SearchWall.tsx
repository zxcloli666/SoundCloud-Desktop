import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { SearchTrackItem } from '../core/gen/rpc';
import type { SelectionKey } from '../selection';
import { Skeleton } from '../ui';
import { CoverTile } from './CoverTile';
import './SearchWall.css';

const GAP = 12;
const MIN_COLS = 2;
const MAX_COLS = 10;
const OVERSCAN_PX = 420;

type Placed = {
  index: number;
  hero: boolean;
  top: number;
  left: number;
  size: number;
  bottom: number;
};

function targetFor(width: number): number {
  if (width >= 2200) return 252;
  if (width >= 1600) return 224;
  if (width >= 1100) return 198;
  return 172;
}

function computeGrid(width: number): { columns: number; cellPx: number } {
  if (width <= 0) return { columns: 5, cellPx: 198 };
  const target = targetFor(width);
  const columns = Math.max(
    MIN_COLS,
    Math.min(MAX_COLS, Math.floor((width + GAP) / (target + GAP))),
  );
  const cellPx = (width - GAP * (columns - 1)) / columns;
  return { columns, cellPx };
}

function isHeroPos(index: number): boolean {
  const m = index % 10;
  return m === 2 || m === 7;
}

function packItems(
  count: number,
  columns: number,
  cellPx: number,
): { placed: Placed[]; totalHeight: number } {
  if (count === 0) return { placed: [], totalHeight: 0 };
  const stride = cellPx + GAP;
  const rows: boolean[][] = [];
  const ensureRow = (r: number) => {
    while (rows.length <= r) rows.push(new Array<boolean>(columns).fill(false));
  };
  let scanRow = 0;
  const placed: Placed[] = new Array(count);
  let maxRow = 0;

  for (let i = 0; i < count; i += 1) {
    const hero = columns >= 2 && isHeroPos(i);
    const span = hero ? 2 : 1;
    let r = scanRow;
    let placedCol = 0;
    let found = false;
    while (!found) {
      ensureRow(r + span - 1);
      const row0 = rows[r];
      const row1 = rows[r + 1];
      const maxCol = columns - span;
      for (let c = 0; c <= maxCol; c += 1) {
        if (span === 1 && row0) {
          if (!row0[c]) {
            row0[c] = true;
            placedCol = c;
            found = true;
            break;
          }
        } else if (row0 && row1 && !row0[c] && !row0[c + 1] && !row1[c] && !row1[c + 1]) {
          row0[c] = true;
          row0[c + 1] = true;
          row1[c] = true;
          row1[c + 1] = true;
          placedCol = c;
          found = true;
          break;
        }
      }
      if (!found) r += 1;
    }
    while (scanRow < rows.length && rows[scanRow]?.every(Boolean)) scanRow += 1;
    const size = span === 2 ? cellPx * 2 + GAP : cellPx;
    const top = r * stride;
    const left = placedCol * stride;
    const bottom = top + size;
    if (r + span > maxRow) maxRow = r + span;
    placed[i] = { index: i, hero, top, left, size, bottom };
  }

  return { placed, totalHeight: Math.max(0, maxRow * stride - GAP) };
}

function initialWallWidth(): number {
  const main = typeof document !== 'undefined' ? document.querySelector('main') : null;
  return main && main.clientWidth > 64 ? main.clientWidth - 32 : 1040;
}

function initialWallWindow(): { top: number; bottom: number } {
  const main = typeof document !== 'undefined' ? document.querySelector('main') : null;
  const h = main && main.clientHeight > 0 ? main.clientHeight : 800;
  return { top: 0, bottom: Math.ceil((h + OVERSCAN_PX) / 160) * 160 };
}

export const SearchWall = memo(function SearchWall({
  items,
  selectionKey,
  vibe = false,
  loading,
  hasMore,
  fetchingMore,
  onMore,
}: {
  items: ReadonlyArray<SearchTrackItem>;
  selectionKey?: SelectionKey | null;
  vibe?: boolean;
  loading: boolean;
  hasMore: boolean;
  fetchingMore: boolean;
  onMore: () => void;
}) {
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const moreRef = useRef({ hasMore, fetchingMore, onMore });
  moreRef.current = { hasMore, fetchingMore, onMore };
  const fillCountRef = useRef(-1);
  const [{ columns, cellPx }, setGrid] = useState(() => computeGrid(initialWallWidth()));
  const [windowY, setWindowY] = useState(initialWallWindow);
  const winRef = useRef(windowY);
  winRef.current = windowY;

  const updateWindow = useCallback(() => {
    const el = wrapRef.current;
    if (!el) return;
    const scroller = el.closest('main');
    if (!scroller) return;
    const box = el.getBoundingClientRect();
    const sBox = scroller.getBoundingClientRect();
    const relTop = Math.max(0, sBox.top - box.top);
    const nextTop = Math.max(0, Math.floor((relTop - OVERSCAN_PX) / 160) * 160);
    const nextBot = Math.ceil((relTop + scroller.clientHeight + OVERSCAN_PX) / 160) * 160;
    if (winRef.current.top !== nextTop || winRef.current.bottom !== nextBot) {
      winRef.current = { top: nextTop, bottom: nextBot };
      setWindowY({ top: nextTop, bottom: nextBot });
    }
    const { hasMore: more, fetchingMore: busy, onMore: load } = moreRef.current;
    if (
      more &&
      !busy &&
      scroller.scrollHeight - scroller.clientHeight - scroller.scrollTop <
        Math.max(420, scroller.clientHeight * 0.6)
    ) {
      load();
    }
  }, []);

  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const measure = () => {
      const next = computeGrid(Math.max(0, el.clientWidth - 32));
      setGrid((prev) =>
        prev.columns === next.columns && Math.abs(prev.cellPx - next.cellPx) < 0.5 ? prev : next,
      );
      updateWindow();
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, [updateWindow]);

  useEffect(() => {
    const el = wrapRef.current;
    const scroller = el?.closest('main');
    if (!scroller) return;
    let raf = 0;
    const onScroll = () => {
      if (raf !== 0) return;
      raf = requestAnimationFrame(() => {
        raf = 0;
        updateWindow();
      });
    };
    scroller.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      scroller.removeEventListener('scroll', onScroll);
      if (raf !== 0) cancelAnimationFrame(raf);
    };
  }, [updateWindow]);

  useEffect(() => {
    if (loading || !hasMore || fetchingMore) return;
    if (items.length === fillCountRef.current) return;
    const scroller = wrapRef.current?.closest('main');
    if (scroller && scroller.scrollHeight <= scroller.clientHeight + 240) {
      fillCountRef.current = items.length;
      moreRef.current.onMore();
    }
  }, [items.length, loading, hasMore, fetchingMore]);

  const { placed, totalHeight } = useMemo(
    () => packItems(items.length, columns, cellPx),
    [items.length, columns, cellPx],
  );

  const visible = useMemo(() => {
    const out: Placed[] = [];
    for (let i = 0; i < placed.length; i += 1) {
      const p = placed[i];
      if (p && p.bottom >= windowY.top && p.top <= windowY.bottom) out.push(p);
    }
    return out;
  }, [placed, windowY.top, windowY.bottom]);

  const showSkeleton = loading && items.length === 0;

  return (
    <div ref={wrapRef} className="sr-wall-wrap">
      {showSkeleton ? (
        <div
          className="sr-wall-sk"
          style={{
            gridTemplateColumns: `repeat(${columns}, 1fr)`,
            gridAutoRows: `${cellPx}px`,
            gap: `${GAP}px`,
          }}
        >
          {Array.from({ length: Math.max(columns * 4, 16) }, (_, i) => (
            <div
              key={i}
              style={{
                gridColumn: i > 0 && (i + 4) % 9 === 0 ? 'span 2' : 'span 1',
                gridRow: i > 0 && (i + 4) % 9 === 0 ? 'span 2' : 'span 1',
              }}
            >
              <Skeleton width="100%" height="100%" radius={16} />
            </div>
          ))}
        </div>
      ) : (
        <div className="sr-wall sr-wall--virtual" style={{ height: `${totalHeight}px` }}>
          {visible.map((p) => {
            const item = items[p.index];
            if (!item) return null;
            return (
              <CoverTile
                key={item.urn}
                item={item}
                source="tracks"
                selectionKey={selectionKey}
                vibe={vibe}
                hero={p.hero}
                moments
                style={{
                  position: 'absolute',
                  width: `${p.size}px`,
                  height: `${p.size}px`,
                  transform: `translate3d(${p.left}px, ${p.top}px, 0)`,
                }}
              />
            );
          })}
        </div>
      )}
      {!showSkeleton && fetchingMore && (
        <div className="sr-wall__more" aria-hidden="true">
          <span className="sr-wall__spin" />
        </div>
      )}
    </div>
  );
});
