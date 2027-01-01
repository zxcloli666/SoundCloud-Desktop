import {
  type AriaRole,
  type CSSProperties,
  type HTMLAttributes,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { useBackHandler } from '../core';
import './MobileSheet.css';

const CLOSE_MS = 300;
const DRAG_START_PX = 4;

type SheetDrag = {
  pointerId: number;
  startY: number;
  startHeight: number;
  collapsedHeight: number;
  maxHeight: number;
  startExpanded: boolean;
  lastY: number;
  lastAt: number;
  velocity: number;
};

export type MobileSheetProps = {
  open: boolean;
  onClose: () => void;
  onClosed?: () => void;
  children: ReactNode;
  className?: string;
  scrimClassName?: string;
  panelClassName?: string;
  panelStyle?: CSSProperties;
  panelRef?: RefObject<HTMLDivElement | null>;
  panelProps?: Omit<HTMLAttributes<HTMLDivElement>, 'className' | 'style'>;
  role?: AriaRole;
  ariaLabel?: string;
  dataUi?: string;
  rootDataUi?: string;
  tabIndex?: number;
  zIndex?: number;
  expandedGap?: number;
  expandedClassName?: string;
  dragSelector?: string;
  showHandle?: boolean;
};

function portalRoot(): HTMLElement {
  return document.getElementById('portal-root') ?? document.body;
}

function classes(...items: Array<string | false | null | undefined>): string {
  return items.filter(Boolean).join(' ');
}

export const MobileSheet = memo(function MobileSheet({
  open,
  onClose,
  onClosed,
  children,
  className,
  scrimClassName,
  panelClassName,
  panelStyle,
  panelRef,
  panelProps,
  role = 'dialog',
  ariaLabel,
  dataUi,
  rootDataUi,
  tabIndex,
  zIndex,
  expandedGap = 0,
  expandedClassName = 'is-expanded',
  dragSelector = '.msheet__grab, [data-sheet-drag]',
  showHandle = true,
}: MobileSheetProps) {
  const [rendered, setRendered] = useState(open);
  const [closing, setClosing] = useState(false);
  const [entering, setEntering] = useState(true);
  const [expanded, setExpanded] = useState(false);
  const [dragging, setDragging] = useState(false);

  const panelRootRef = useRef<HTMLDivElement | null>(null);
  const scrimRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<SheetDrag | null>(null);
  const collapsedHeightRef = useRef<number | null>(null);
  const closeTimerRef = useRef<number | null>(null);
  const snapTimerRef = useRef<number | null>(null);
  const enterTimerRef = useRef<number | null>(null);
  const closingRef = useRef(false);

  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;
  const onClosedRef = useRef(onClosed);
  onClosedRef.current = onClosed;

  const setPanelRef = useCallback(
    (node: HTMLDivElement | null) => {
      panelRootRef.current = node;
      if (panelRef) panelRef.current = node;
    },
    [panelRef],
  );

  const clearPanelStyles = useCallback(() => {
    const panel = panelRootRef.current;
    if (panel) {
      panel.style.transition = '';
      panel.style.height = '';
      panel.style.maxHeight = '';
      panel.style.transform = '';
    }
    if (scrimRef.current) scrimRef.current.style.opacity = '';
  }, []);

  const beginEnter = useCallback(() => {
    if (enterTimerRef.current !== null) window.clearTimeout(enterTimerRef.current);
    setEntering(true);
    enterTimerRef.current = window.setTimeout(() => {
      enterTimerRef.current = null;
      setEntering(false);
    }, 360);
  }, []);

  const startClosing = useCallback(() => {
    if (closingRef.current) return;
    closingRef.current = true;
    setClosing(true);
    if (closeTimerRef.current !== null) window.clearTimeout(closeTimerRef.current);
    closeTimerRef.current = window.setTimeout(() => {
      closeTimerRef.current = null;
      closingRef.current = false;
      setRendered(false);
      setClosing(false);
      onClosedRef.current?.();
    }, CLOSE_MS);
  }, []);

  const requestClose = useCallback(() => {
    if (closingRef.current) return;
    startClosing();
    onCloseRef.current();
  }, [startClosing]);

  useBackHandler(rendered && !closing, requestClose);

  useEffect(() => {
    if (open) {
      const wasClosing = closingRef.current;
      const wasRendered = rendered;
      if (closeTimerRef.current !== null) {
        window.clearTimeout(closeTimerRef.current);
        closeTimerRef.current = null;
      }
      closingRef.current = false;
      if (wasClosing || !wasRendered) {
        setClosing(false);
        clearPanelStyles();
        setExpanded(false);
        setDragging(false);
        dragRef.current = null;
        if (wasClosing) beginEnter();
      }
      setRendered(true);
      return;
    }
    if (!rendered) return;
    if (!closingRef.current) startClosing();
  }, [open, rendered, startClosing, clearPanelStyles, beginEnter]);

  useEffect(() => {
    if (!rendered) return;
    beginEnter();
  }, [rendered, beginEnter]);

  useEffect(() => {
    if (!closing) return;
    if (snapTimerRef.current !== null) {
      window.clearTimeout(snapTimerRef.current);
      snapTimerRef.current = null;
    }
    if (enterTimerRef.current !== null) {
      window.clearTimeout(enterTimerRef.current);
      enterTimerRef.current = null;
    }
    dragRef.current = null;
    setDragging(false);
    setEntering(false);
    clearPanelStyles();
  }, [closing, clearPanelStyles]);

  useEffect(
    () => () => {
      if (closeTimerRef.current !== null) window.clearTimeout(closeTimerRef.current);
      if (snapTimerRef.current !== null) window.clearTimeout(snapTimerRef.current);
      if (enterTimerRef.current !== null) window.clearTimeout(enterTimerRef.current);
    },
    [],
  );

  const onSheetPointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (closing || dragRef.current) return;
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    const target = event.target;
    if (!(target instanceof Element)) return;
    if (target.closest('button, a, input, select, textarea, [role="slider"], [data-no-drag]')) {
      return;
    }
    if (!target.closest(dragSelector)) return;
    const panel = panelRootRef.current;
    if (!panel) return;
    const startHeight = panel.getBoundingClientRect().height;
    const collapsedHeight = expanded ? (collapsedHeightRef.current ?? startHeight) : startHeight;
    if (!expanded) collapsedHeightRef.current = startHeight;
    const maxHeight = Math.max(collapsedHeight, window.innerHeight - expandedGap);
    dragRef.current = {
      pointerId: event.pointerId,
      startY: event.clientY,
      startHeight,
      collapsedHeight,
      maxHeight,
      startExpanded: expanded,
      lastY: event.clientY,
      lastAt: performance.now(),
      velocity: 0,
    };
    if (enterTimerRef.current !== null) {
      window.clearTimeout(enterTimerRef.current);
      enterTimerRef.current = null;
    }
    if (snapTimerRef.current !== null) {
      window.clearTimeout(snapTimerRef.current);
      snapTimerRef.current = null;
    }
    setEntering(false);
    setDragging(true);
    event.currentTarget.setPointerCapture?.(event.pointerId);
    panel.style.transition = 'none';
    panel.style.height = `${startHeight}px`;
    panel.style.maxHeight = 'none';
  };

  const onSheetPointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = dragRef.current;
    if (!drag || drag.pointerId !== event.pointerId) return;
    const panel = panelRootRef.current;
    if (!panel) return;
    event.preventDefault();
    const now = performance.now();
    const dt = Math.max(1, now - drag.lastAt);
    drag.velocity = (event.clientY - drag.lastY) / dt;
    drag.lastY = event.clientY;
    drag.lastAt = now;
    const dy = event.clientY - drag.startY;
    if (Math.abs(dy) < DRAG_START_PX) return;
    const desired = drag.startHeight - dy;
    const height = Math.min(drag.maxHeight, Math.max(drag.collapsedHeight, desired));
    const translate = Math.max(0, drag.collapsedHeight - desired);
    panel.style.height = `${height}px`;
    panel.style.transform = `translate3d(0, ${translate}px, 0)`;
    if (scrimRef.current) {
      scrimRef.current.style.opacity = String(
        Math.max(0, 1 - translate / Math.max(1, drag.collapsedHeight * 0.85)),
      );
    }
  };

  const finishSheetDrag = (event: ReactPointerEvent<HTMLDivElement>, cancelled: boolean) => {
    const drag = dragRef.current;
    if (!drag || drag.pointerId !== event.pointerId) return;
    dragRef.current = null;
    const panel = panelRootRef.current;
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    const dy = event.clientY - drag.startY;
    const desired = drag.startHeight - dy;
    const height = Math.min(drag.maxHeight, Math.max(drag.collapsedHeight, desired));
    const translate = Math.max(0, drag.collapsedHeight - desired);
    let nextExpanded = drag.startExpanded;
    let dismiss = false;
    if (!cancelled && Math.abs(dy) >= DRAG_START_PX) {
      const dismissThreshold = Math.min(140, drag.collapsedHeight * 0.22);
      if (translate > 0) {
        dismiss = translate > dismissThreshold || (drag.velocity > 0.35 && translate > 18);
        if (!dismiss) nextExpanded = false;
      } else if (drag.startExpanded) {
        const collapseThreshold =
          drag.collapsedHeight + (drag.maxHeight - drag.collapsedHeight) * 0.45;
        nextExpanded =
          height > collapseThreshold ||
          (drag.velocity < -0.35 && height > drag.collapsedHeight + 20);
      } else {
        const expandThreshold = Math.min(96, (drag.maxHeight - drag.collapsedHeight) * 0.35);
        nextExpanded =
          height - drag.collapsedHeight > expandThreshold ||
          (drag.velocity < -0.35 && height > drag.collapsedHeight + 20);
      }
    }
    setDragging(false);
    if (dismiss) {
      setExpanded(false);
      if (panel) {
        panel.style.transition = 'transform 280ms var(--ease-apple)';
        panel.style.height = `${drag.collapsedHeight}px`;
        panel.style.maxHeight = 'none';
        panel.style.transform = 'translate3d(0, 100%, 0)';
      }
      if (scrimRef.current) scrimRef.current.style.opacity = '0';
      requestClose();
      return;
    }
    setExpanded(nextExpanded);
    if (panel) {
      if (Math.abs(dy) >= DRAG_START_PX) {
        panel.style.transition =
          'height 320ms var(--ease-apple), max-height 320ms var(--ease-apple), transform 280ms var(--ease-apple)';
        panel.style.height = `${nextExpanded ? drag.maxHeight : drag.collapsedHeight}px`;
        panel.style.transform = 'translate3d(0, 0, 0)';
      }
    }
    if (scrimRef.current) scrimRef.current.style.opacity = '';
    if (snapTimerRef.current !== null) window.clearTimeout(snapTimerRef.current);
    snapTimerRef.current = window.setTimeout(
      () => {
        snapTimerRef.current = null;
        clearPanelStyles();
      },
      Math.abs(dy) >= DRAG_START_PX ? 340 : 0,
    );
  };

  if (!rendered) return null;

  const panelClass = classes(
    'msheet__panel',
    panelClassName,
    entering && 'is-entering',
    expanded && expandedClassName,
    dragging && 'is-dragging',
    closing && 'is-closing',
  );
  const rootClass = classes('msheet', className);
  const scrimClass = classes('msheet__scrim', scrimClassName, closing && 'is-closing');

  return createPortal(
    <div
      className={rootClass}
      data-ui={rootDataUi}
      data-state={closing ? 'closing' : 'open'}
      style={zIndex !== undefined ? { zIndex } : undefined}
    >
      <div ref={scrimRef} className={scrimClass} aria-hidden="true" onClick={requestClose} />
      <div
        {...panelProps}
        ref={setPanelRef}
        role={role}
        aria-label={ariaLabel}
        data-ui={dataUi}
        data-state={closing ? 'closing' : 'open'}
        tabIndex={tabIndex}
        style={panelStyle}
        className={panelClass}
        onPointerDown={onSheetPointerDown}
        onPointerMove={onSheetPointerMove}
        onPointerUp={(event) => finishSheetDrag(event, false)}
        onPointerCancel={(event) => finishSheetDrag(event, true)}
      >
        {showHandle && (
          <div className="msheet__grab" aria-hidden="true">
            <span className="msheet__grab-bar" />
          </div>
        )}
        {children}
      </div>
    </div>,
    portalRoot(),
  );
});
