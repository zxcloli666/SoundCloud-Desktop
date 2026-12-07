import {
  type KeyboardEvent,
  memo,
  type PointerEvent,
  type RefObject,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { useSlice } from '../core';
import type { QueueListItem } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { startQueueDrag } from './QueueDrag';
import { handleQueueKeyDown } from './QueueKeys';
import { type QueueDragMeta, QueueRow, QueueRowLifted } from './QueueRow';
import { AutoplayHint, PlayedToggle, QueueSection } from './QueueSection';

const EMPTY_ITEMS: ReadonlyArray<QueueListItem> = [];
const OVERSCAN = 8;

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

function findFirstAtOrAfter(items: ReadonlyArray<QueueListItem>, y: number): number {
  let lo = 0;
  let hi = items.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    const it = items[mid];
    if (it && it.y + it.height <= y) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

const QueueVirtualWindow = memo(function QueueVirtualWindow({
  items,
  totalHeight,
  scrollRef,
}: {
  items: ReadonlyArray<QueueListItem>;
  totalHeight: number;
  scrollRef: RefObject<HTMLDivElement | null>;
}) {
  const listRef = useRef<HTMLDivElement | null>(null);
  const ghostRef = useRef<HTMLDivElement | null>(null);
  const lineRef = useRef<HTMLDivElement | null>(null);
  const itemsRef = useRef(items);
  itemsRef.current = items;
  const [dragMeta, setDragMeta] = useState<QueueDragMeta | null>(null);
  const [range, setRange] = useState<[number, number]>(() => [0, Math.min(items.length, 24)]);
  const rangeRef = useRef(range);
  rangeRef.current = range;

  const computeRange = useCallback(
    (cur: ReadonlyArray<QueueListItem> = itemsRef.current) => {
      const list = listRef.current;
      const scroller = scrollRef.current;
      if (!list || !scroller || cur.length === 0) {
        if (rangeRef.current[0] !== 0 || rangeRef.current[1] !== 0) {
          const zero: [number, number] = [0, 0];
          rangeRef.current = zero;
          setRange(zero);
        }
        return;
      }
      const listTop = list.getBoundingClientRect().top;
      const scrollerTop = scroller.getBoundingClientRect().top;
      const viewTop = Math.max(0, scrollerTop - listTop);
      const viewBottom = viewTop + scroller.clientHeight;
      const first = findFirstAtOrAfter(cur, viewTop);
      const last = findFirstAtOrAfter(cur, viewBottom);
      const start = Math.max(0, first - OVERSCAN);
      const end = Math.min(cur.length, last + OVERSCAN + 1);
      if (start !== rangeRef.current[0] || end !== rangeRef.current[1]) {
        const next: [number, number] = [start, end];
        rangeRef.current = next;
        setRange(next);
      }
    },
    [scrollRef],
  );

  useEffect(() => {
    computeRange(items);
  }, [computeRange, items]);

  useEffect(() => {
    const scroller = scrollRef.current;
    if (!scroller) return;
    const onScroll = () => computeRange();
    const ro = new ResizeObserver(() => computeRange());
    ro.observe(scroller);
    scroller.addEventListener('scroll', onScroll, { passive: true });
    return () => {
      scroller.removeEventListener('scroll', onScroll);
      ro.disconnect();
    };
  }, [computeRange, scrollRef]);

  const onGripDown = useCallback(
    (event: PointerEvent<HTMLSpanElement>, meta: QueueDragMeta) => {
      startQueueDrag({
        event,
        meta,
        itemsRef,
        listRef,
        scrollRef,
        ghostRef,
        lineRef,
        onStart: setDragMeta,
        onEnd: () => setDragMeta(null),
      });
    },
    [scrollRef],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLDivElement>) => {
      handleQueueKeyDown({
        event,
        items: itemsRef.current,
        listRef,
        scrollRef,
        onSyncRange: computeRange,
      });
    },
    [computeRange, scrollRef],
  );

  const start = Math.min(range[0], items.length);
  const end = Math.min(range[1], items.length);
  const visible = items.slice(start, end);

  return (
    <>
      <div
        ref={listRef}
        role="list"
        onKeyDown={onKeyDown}
        className="q-list"
        style={{ height: `${totalHeight}px` }}
      >
        {visible.map((item, offset) => {
          const at = start + offset;
          return (
            <div
              key={item.key}
              role="listitem"
              className="q-slot"
              style={{
                height: `${item.height}px`,
                transform: `translate3d(0, ${item.y}px, 0)`,
              }}
            >
              {item.kind === 'played' ? (
                <PlayedToggle count={item.count} open={item.open} at={at} />
              ) : item.kind === 'section' ? (
                <QueueSection group={item.group} count={item.count} autoplay={item.autoplay} />
              ) : item.kind === 'hint' ? (
                <AutoplayHint />
              ) : (
                <QueueRow
                  itemKey={item.key}
                  urn={item.urn}
                  title={item.title}
                  artist={item.artist}
                  coverRaw={item.coverRaw}
                  durationMs={item.durationMs}
                  hasVideo={item.hasVideo}
                  local={item.local}
                  index={item.index}
                  at={at}
                  tone={item.tone}
                  group={item.group}
                  sortable={item.sortable}
                  dragging={dragMeta?.key === item.key}
                  onGripDown={onGripDown}
                />
              )}
            </div>
          );
        })}
        <div ref={lineRef} className="q-drop-line" aria-hidden="true" />
      </div>

      {dragMeta &&
        createPortal(
          <div ref={ghostRef} className="q-ghost" aria-hidden="true">
            <QueueRowLifted
              title={dragMeta.title}
              artist={dragMeta.artist}
              coverRaw={dragMeta.coverRaw}
            />
          </div>,
          portalRoot(),
        )}
    </>
  );
});

export const QueueList = memo(function QueueList({
  scrollRef,
}: {
  scrollRef: RefObject<HTMLDivElement | null>;
}) {
  const items = useSlice('ui.queue_list', (l) => l?.items ?? EMPTY_ITEMS);
  const totalHeight = useSlice('ui.queue_list', (l) => l?.totalHeight ?? 0);

  return (
    <ProfileScope id="queue-virtual-window">
      <QueueVirtualWindow items={items} totalHeight={totalHeight} scrollRef={scrollRef} />
    </ProfileScope>
  );
});
