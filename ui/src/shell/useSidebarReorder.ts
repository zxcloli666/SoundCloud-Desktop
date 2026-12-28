import {
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';

const DRAG_THRESHOLD_PX = 5;

function hitTestSidebarItem(
  x: number,
  y: number,
  group: string,
  draggingId: string,
): string | null {
  const els = document.elementsFromPoint(x, y);
  for (const el of els) {
    const item = el.closest<HTMLElement>('[data-sidebar-drag-id]');
    if (!item) continue;
    if (item.getAttribute('data-sidebar-drag-group') !== group) continue;
    const id = item.getAttribute('data-sidebar-drag-id');
    if (id && id !== draggingId) return id;
  }
  return null;
}

export function useSidebarReorder() {
  const [draggingKey, setDraggingKey] = useState<string | null>(null);
  const [overKey, setOverKey] = useState<string | null>(null);
  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => () => cleanupRef.current?.(), []);

  const beginDrag = useCallback(
    (
      group: string,
      id: string,
      onMove: (from: string, to: string) => void,
      event: ReactPointerEvent<HTMLElement>,
    ) => {
      if (event.button !== 0) return;
      const target =
        event.target instanceof Element
          ? event.target
          : event.target instanceof Node
            ? event.target.parentElement
            : null;
      if (target?.closest('[data-no-drag]')) return;

      cleanupRef.current?.();
      const startX = event.clientX;
      const startY = event.clientY;
      let active = false;
      let overId: string | null = null;
      const key = `${group}:${id}`;
      const prevCursor = document.body.style.cursor;

      const onMovePointer = (e: PointerEvent) => {
        if (!active) {
          if (Math.hypot(e.clientX - startX, e.clientY - startY) < DRAG_THRESHOLD_PX) return;
          active = true;
          setDraggingKey(key);
          document.body.style.cursor = 'grabbing';
          window.getSelection()?.removeAllRanges();
        }
        overId = hitTestSidebarItem(e.clientX, e.clientY, group, id);
        setOverKey(overId ? `${group}:${overId}` : null);
      };

      const finish = (commit: boolean) => {
        cleanupRef.current?.();
        if (!active) return;

        const blockClick = (ev: MouseEvent) => {
          ev.preventDefault();
          ev.stopPropagation();
        };
        window.addEventListener('click', blockClick, { capture: true, once: true });
        window.setTimeout(
          () => window.removeEventListener('click', blockClick, { capture: true }),
          120,
        );

        if (commit && overId && overId !== id) {
          onMove(id, overId);
        }
      };

      const onUp = () => finish(true);
      const onCancel = () => finish(false);
      const onKeyDown = (e: KeyboardEvent) => {
        if (e.key === 'Escape') finish(false);
      };

      window.addEventListener('pointermove', onMovePointer, { passive: true });
      window.addEventListener('pointerup', onUp);
      window.addEventListener('pointercancel', onCancel);
      window.addEventListener('keydown', onKeyDown);

      cleanupRef.current = () => {
        window.removeEventListener('pointermove', onMovePointer);
        window.removeEventListener('pointerup', onUp);
        window.removeEventListener('pointercancel', onCancel);
        window.removeEventListener('keydown', onKeyDown);
        if (active) {
          document.body.style.cursor = prevCursor;
          setDraggingKey(null);
          setOverKey(null);
        }
        cleanupRef.current = null;
      };
    },
    [],
  );

  return { draggingKey, overKey, beginDrag };
}
