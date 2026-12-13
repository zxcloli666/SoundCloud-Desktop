import {
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useEffect,
  useRef,
  useState,
} from 'react';
import { useT } from '../../i18n';
import { GripIcon } from '../../ui';

export type LayoutListItem = {
  id: string;
  icon: ReactNode;
  label: ReactNode;
  hint?: string;
  dimmed?: boolean;
  fixed?: boolean;
  trailing?: ReactNode;
};

type DragState = {
  id: string;
  startIndex: number;
  overIndex: number;
  startY: number;
  deltaY: number;
  step: number;
  minDy: number;
  maxDy: number;
  centers: number[];
  active: boolean;
  pointerId: number;
};

const DRAG_THRESHOLD_PX = 4;

function clamp(v: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, v));
}

function findOverIndex(
  items: readonly LayoutListItem[],
  centers: readonly number[],
  currentCenter: number,
  fallback: number,
): number {
  let best = fallback;
  let bestDist = Number.POSITIVE_INFINITY;
  for (let i = 0; i < items.length; i += 1) {
    if (items[i]?.fixed) continue;
    const dist = Math.abs(currentCenter - (centers[i] ?? 0));
    if (dist < bestDist) {
      bestDist = dist;
      best = i;
    }
  }
  return best;
}

export const RowIconButton = memo(function RowIconButton({
  label,
  active,
  onClick,
  children,
}: {
  label: string;
  active?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={active}
      onClick={onClick}
      className={active ? 'ap-list-btn is-active' : 'ap-list-btn'}
    >
      {children}
    </button>
  );
});

export const LayoutList = memo(function LayoutList({
  items,
  onMove,
}: {
  items: readonly LayoutListItem[];
  onMove: (from: string, to: string) => void;
}) {
  const t = useT();
  const listRef = useRef<HTMLDivElement | null>(null);
  const itemsRef = useRef(items);
  itemsRef.current = items;
  const onMoveRef = useRef(onMove);
  onMoveRef.current = onMove;

  const [drag, setDrag] = useState<DragState | null>(null);
  const dragRef = useRef<DragState | null>(null);
  dragRef.current = drag;
  const dragging = drag !== null;

  useEffect(() => {
    if (!dragging) return;
    const onPointerMove = (e: PointerEvent) => {
      const cur = dragRef.current;
      if (!cur || e.pointerId !== cur.pointerId) return;
      const rawDy = e.clientY - cur.startY;
      const active = cur.active || Math.abs(rawDy) >= DRAG_THRESHOLD_PX;
      if (!active) return;
      const deltaY = clamp(rawDy, cur.minDy, cur.maxDy);
      const startCenter = cur.centers[cur.startIndex] ?? 0;
      const overIndex = findOverIndex(
        itemsRef.current,
        cur.centers,
        startCenter + deltaY,
        cur.overIndex,
      );
      setDrag({ ...cur, active: true, deltaY, overIndex });
    };
    const finish = (e: PointerEvent, commit: boolean) => {
      const cur = dragRef.current;
      if (!cur || e.pointerId !== cur.pointerId) return;
      setDrag(null);
      if (commit && cur.active && cur.overIndex !== cur.startIndex) {
        const target = itemsRef.current[cur.overIndex];
        if (target && !target.fixed) {
          onMoveRef.current(cur.id, target.id);
        }
      }
    };
    const onPointerUp = (e: PointerEvent) => finish(e, true);
    const onPointerCancel = (e: PointerEvent) => finish(e, false);
    window.addEventListener('pointermove', onPointerMove);
    window.addEventListener('pointerup', onPointerUp);
    window.addEventListener('pointercancel', onPointerCancel);
    return () => {
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', onPointerUp);
      window.removeEventListener('pointercancel', onPointerCancel);
    };
  }, [dragging]);

  const startDrag = (
    e: ReactPointerEvent<HTMLButtonElement>,
    item: LayoutListItem,
    idx: number,
  ) => {
    if (e.button !== 0 || item.fixed) return;
    const list = listRef.current;
    if (!list) return;
    const rows = Array.from(list.querySelectorAll<HTMLElement>('[data-layout-id]'));
    const rects = rows.map((el) => el.getBoundingClientRect());
    const own = rects[idx];
    if (!own) return;
    const centers = rects.map((r) => r.top + r.height / 2);
    const step =
      rects.length > 1
        ? Math.abs((rects[1]?.top ?? own.top) - (rects[0]?.top ?? own.top))
        : own.height + 4;
    const firstMovable = items.findIndex((x) => !x.fixed);
    let lastMovable = idx;
    for (let i = items.length - 1; i >= 0; i -= 1) {
      if (!items[i]?.fixed) {
        lastMovable = i;
        break;
      }
    }
    const minRect = rects[firstMovable >= 0 ? firstMovable : idx] ?? own;
    const maxRect = rects[lastMovable] ?? own;
    e.preventDefault();
    setDrag({
      id: item.id,
      startIndex: idx,
      overIndex: idx,
      startY: e.clientY,
      deltaY: 0,
      step: step > 0 ? step : own.height + 4,
      minDy: minRect.top - own.top,
      maxDy: maxRect.bottom - own.bottom,
      centers,
      active: false,
      pointerId: e.pointerId,
    });
  };

  const stepMove = (id: string, delta: -1 | 1) => {
    const idx = items.findIndex((i) => i.id === id);
    const next = items[idx + delta];
    if (idx < 0 || !next || next.fixed) return;
    onMove(id, next.id);
  };

  return (
    <div ref={listRef} className={drag?.active ? 'ap-list is-sorting' : 'ap-list'}>
      {items.map((item, idx) => {
        const isLifted = drag?.active && drag.id === item.id;
        let shiftY = 0;
        if (drag?.active && !isLifted && !item.fixed) {
          if (drag.startIndex < drag.overIndex && idx > drag.startIndex && idx <= drag.overIndex) {
            shiftY = -drag.step;
          } else if (
            drag.startIndex > drag.overIndex &&
            idx >= drag.overIndex &&
            idx < drag.startIndex
          ) {
            shiftY = drag.step;
          }
        }
        const style = isLifted
          ? { transform: `translate3d(0, ${drag.deltaY}px, 0)` }
          : drag?.active
            ? { transform: `translate3d(0, ${shiftY}px, 0)` }
            : undefined;
        return (
          <div
            key={item.id}
            data-layout-id={item.id}
            className={isLifted ? 'ap-list-row is-lifted' : 'ap-list-row'}
            style={style}
          >
            {item.fixed ? (
              <span className="ap-list-grip-gap" />
            ) : (
              <button
                type="button"
                className="ap-list-grip"
                aria-label={t('apLayoutDrag')}
                title={t('apLayoutDrag')}
                onPointerDown={(e) => startDrag(e, item, idx)}
                onKeyDown={(e) => {
                  if (e.key === 'ArrowUp') {
                    e.preventDefault();
                    stepMove(item.id, -1);
                  } else if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    stepMove(item.id, 1);
                  }
                }}
              >
                <GripIcon size={15} />
              </button>
            )}
            <span className={item.dimmed ? 'ap-list-icon is-dim' : 'ap-list-icon'}>
              {item.icon}
            </span>
            <div className="ap-list-text">
              <div className={item.dimmed ? 'ap-list-title is-dim' : 'ap-list-title'}>
                {item.label}
              </div>
              {item.hint && <div className="ap-list-hint">{item.hint}</div>}
            </div>
            {item.trailing}
          </div>
        );
      })}
    </div>
  );
});
