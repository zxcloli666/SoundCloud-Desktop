export const OVERSCAN = 6;
export const BOTTOM_SLACK = 72;
export const LOAD_EDGE_PX = 240;
export const TOP_PAD = 10;
export const BOTTOM_PAD = 14;
export const UNREAD_KEY = 'unread';
export const UNREAD_TOP_GAP = 8;

export interface VirtualTimelineHandle {
  scrollToBottom: (smooth?: boolean) => void;
  scrollToKey: (key: string) => boolean;
  isAtBottom: () => boolean;
}

export interface VisibleRange {
  start: number;
  end: number;
  firstVisible: number;
  lastVisible: number;
}

export interface OffsetLayout {
  offsets: number[];
  total: number;
}

export const EMPTY_LAYOUT: OffsetLayout = { offsets: [0], total: 0 };

export function estimateHeight(key: string): number {
  if (key.startsWith('day:') || key === UNREAD_KEY || key.startsWith('sys:')) {
    return 34;
  }
  return 64;
}

export function computeOffsets(
  rows: readonly string[],
  heights: Map<string, number>,
): OffsetLayout {
  const n = rows.length;
  const offsets = new Array<number>(n + 1);
  offsets[0] = TOP_PAD;
  for (let i = 0; i < n; i += 1) {
    const key = rows[i] ?? '';
    const prev = offsets[i] ?? TOP_PAD;
    offsets[i + 1] = prev + (heights.get(key) ?? estimateHeight(key));
  }
  return { offsets, total: (offsets[n] ?? TOP_PAD) + BOTTOM_PAD };
}

export function lowerBound(offsets: number[], target: number): number {
  let lo = 0;
  let hi = offsets.length - 1;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if ((offsets[mid + 1] ?? 0) <= target) {
      lo = mid + 1;
    } else {
      hi = mid;
    }
  }
  return lo;
}

export function firstMessageKey(rows: readonly string[]): string | null {
  for (let i = 0; i < rows.length; i += 1) {
    const r = rows[i];
    if (r?.startsWith('msg:')) return r;
  }
  return null;
}

export function pickAnchorIndex(rows: readonly string[], firstVis: number): number {
  const cur = rows[firstVis];
  if (cur && !cur.startsWith('msg:') && firstVis + 1 < rows.length) {
    return firstVis + 1;
  }
  return firstVis;
}

function buildRowIndexMap(rows: readonly string[]): Map<string, number> {
  const indexMap = new Map<string, number>();
  for (let i = 0; i < rows.length; i += 1) {
    const key = rows[i];
    if (key !== undefined) indexMap.set(key, i);
  }
  return indexMap;
}

export function syncDomOffsets(
  rows: readonly string[],
  heights: Map<string, number>,
  canvas: HTMLDivElement | null,
  nodes: Map<string, HTMLDivElement>,
): OffsetLayout {
  const next = computeOffsets(rows, heights);
  if (canvas) {
    canvas.style.height = `${next.total}px`;
  }
  if (nodes.size > 0) {
    const indexMap = buildRowIndexMap(rows);
    for (const [key, node] of nodes) {
      const idx = indexMap.get(key);
      if (idx !== undefined) {
        node.style.transform = `translateY(${next.offsets[idx] ?? 0}px)`;
      }
    }
  }
  return next;
}

export function applyMeasuredEntries(
  entries: ResizeObserverEntry[],
  rows: readonly string[],
  heights: Map<string, number>,
  atBottom: boolean,
  anchorKey: string | null,
): { changed: boolean; scrollDelta: number } {
  let changed = false;
  let scrollDelta = 0;
  let indexMap: Map<string, number> | null = null;
  let anchorIdx = -1;
  if (!atBottom && anchorKey && entries.length > 0) {
    indexMap = buildRowIndexMap(rows);
    anchorIdx = indexMap.get(anchorKey) ?? -1;
  }
  for (const entry of entries) {
    const node = entry.target as HTMLDivElement;
    const key = node.dataset.rowKey;
    if (!key) continue;
    const h = Math.ceil(entry.borderBoxSize?.[0]?.blockSize ?? node.getBoundingClientRect().height);
    if (h <= 0) continue;
    const prev = heights.get(key) ?? estimateHeight(key);
    if (Math.abs(h - prev) > 0.5) {
      heights.set(key, h);
      changed = true;
      if (indexMap && anchorIdx > 0) {
        const idx = indexMap.get(key);
        if (idx !== undefined && idx < anchorIdx) scrollDelta += h - prev;
      }
    }
  }
  return { changed, scrollDelta };
}
