import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';

const CloseContext = createContext<() => void>(() => {});

export function useRoomPopoverClose(): () => void {
  return useContext(CloseContext);
}

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

export function RoomPopover({
  open,
  onOpenChange,
  width,
  trigger,
  children,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  width: number;
  trigger: ReactNode;
  children: ReactNode;
}) {
  const anchorRef = useRef<HTMLDivElement | null>(null);
  const popRef = useRef<HTMLDivElement | null>(null);
  const [pos, setPos] = useState<{ top: number; left: number; maxH: number }>({
    top: 0,
    left: 0,
    maxH: 420,
  });
  const closeParent = useContext(CloseContext);

  const closeAll = useCallback(() => {
    onOpenChange(false);
    closeParent();
  }, [onOpenChange, closeParent]);

  useLayoutEffect(() => {
    if (!open) return;
    const place = () => {
      const rect = anchorRef.current?.getBoundingClientRect();
      if (!rect) return;
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      const left = Math.max(12, Math.min(rect.left, vw - width - 12));
      const top = Math.min(rect.bottom + 8, vh - 120);
      const maxH = Math.max(160, vh - top - 14);
      setPos({ top, left, maxH });
    };
    place();
    window.addEventListener('resize', place);
    return () => window.removeEventListener('resize', place);
  }, [open, width]);

  useEffect(() => {
    if (!open) return;
    const onDown = (event: PointerEvent) => {
      const target = event.target as Node | null;
      if (!target) return;
      if (anchorRef.current?.contains(target) || popRef.current?.contains(target)) return;
      onOpenChange(false);
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onOpenChange(false);
      }
    };
    window.addEventListener('pointerdown', onDown, true);
    window.addEventListener('keydown', onKey, true);
    return () => {
      window.removeEventListener('pointerdown', onDown, true);
      window.removeEventListener('keydown', onKey, true);
    };
  }, [open, onOpenChange]);

  return (
    <div ref={anchorRef} className="ch-rm-pop-anchor">
      {trigger}
      {open &&
        createPortal(
          <div
            ref={popRef}
            className="ch-rm-popover"
            style={{ width, top: pos.top, left: pos.left, maxHeight: pos.maxH }}
          >
            <CloseContext.Provider value={closeAll}>{children}</CloseContext.Provider>
          </div>,
          portalRoot(),
        )}
    </div>
  );
}
