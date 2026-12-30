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
import { usePointerReorder } from '../ui/usePointerReorder';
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

function computeWindow(
  items: ReadonlyArray<QueueListItem>,
  viewTop: number,
  viewBottom: number,
): [number, number] {
  if (items.length === 0) return [0, 0];
  const first = findFirstAtOrAfter(items, viewTop);
  const last = findFirstAtOrAfter(items, viewBottom);
  return [Math.max(0, first - OVERSCAN), Math.min(items.length, last + OVERSCAN + 1)];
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
  const [viewport, setViewport] = useState<{ top: number; bottom: number }>(() => ({
    top: 0,
    bottom: scrollRef.current?.clientHeight || 680,
  }));

  const [start, end] = computeWindow(items, viewport.top, viewport.bottom);
  const rangeRef = useRef<[number, number]>([start, end]);
  rangeRef.current = [start, end];

  const syncViewport = useCallback(() => {
    const list = listRef.current;
    const scroller = scrollRef.current;
    if (!list || !scroller) return;
    const listTop = list.getBoundingClientRect().top;
    const scrollerTop = scroller.getBoundingClientRect().top;
    const nextTop = Math.max(0, scrollerTop - listTop);
    const nextBottom = nextTop + scroller.clientHeight;
    const [nextStart, nextEnd] = computeWindow(itemsRef.current, nextTop, nextBottom);
    if (nextStart !== rangeRef.current[0] || nextEnd !== rangeRef.current[1]) {
      setViewport({ top: nextTop, bottom: nextBottom });
    }
  }, [scrollRef]);

  useEffect(() => {
    const scroller = scrollRef.current;
    if (!scroller) return;
    const ro = new ResizeObserver(syncViewport);
    ro.observe(scroller);
    scroller.addEventListener('scroll', syncViewport, { passive: true });
    return () => {
      scroller.removeEventListener('scroll', syncViewport);
      ro.disconnect();
    };
  }, [scrollRef, syncViewport]);

  const begin = usePointerReorder();
  const onGripDown = useCallback(
    (event: PointerEvent<HTMLSpanElement>, meta: QueueDragMeta) => {
      startQueueDrag({
        begin,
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
    [begin, scrollRef],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLDivElement>) => {
      handleQueueKeyDown({
        event,
        items: itemsRef.current,
        listRef,
        scrollRef,
        onSyncRange: syncViewport,
      });
    },
    [scrollRef, syncViewport],
  );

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
              data-q-at={at}
              data-q-index={item.kind === 'track' ? item.index : undefined}
              className="q-slot"
              style={{
                height: `${item.height}px`,
                transform: `translate3d(0, ${item.y}px, 0)`,
              }}
            >
              {item.kind === 'played' ? (
                <PlayedToggle count={item.count} open={item.open} />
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
                  artistRoute={item.artist_route}
                  coverRaw={item.cover_raw}
                  durationMs={item.duration_ms}
                  rating={item.rating}
                  liked={item.liked}
                  superliked={item.superliked}
                  hasVideo={item.has_video}
                  local={item.local}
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
  const totalHeight = useSlice('ui.queue_list', (l) => l?.total_height ?? 0);

  return (
    <ProfileScope id="queue-virtual-window">
      <QueueVirtualWindow items={items} totalHeight={totalHeight} scrollRef={scrollRef} />
    </ProfileScope>
  );
});
