import {
  createContext,
  type MouseEventHandler,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../core';
import type { Zone } from '../core/gen/rpc';
import { useT } from '../i18n';
import { IconButton, NextIcon, PrevIcon } from '../ui';
import { renderPlayerButton } from './PlayerButtons';
import { PlayPauseBtn } from './PlayerTransport';

export type PlayerSurface = 'player' | 'deck';

type BoardState = {
  surface: PlayerSurface;
  dragging: string | null;
  overZone: Zone | null;
  beginPointerDrag: (id: string, event: ReactPointerEvent<HTMLElement>) => void;
};

const BoardCtx = createContext<BoardState | null>(null);

const EMPTY: readonly string[] = [];
const DRAG_THRESHOLD_PX = 5;
const BLOCKED_ZONE_DRAG_SELECTOR =
  '[data-no-drag], [role="slider"], input, textarea, select, [contenteditable="true"], [contenteditable=""]';

function sameIds(a: readonly string[], b: readonly string[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export function readZone(el: Element | null): Zone | null {
  const raw = el?.getAttribute('data-zone');
  if (raw === 'title' || raw === 'left' || raw === 'before' || raw === 'after' || raw === 'right') {
    return raw;
  }
  return null;
}

export function shouldIgnoreZoneDragTarget(target: EventTarget | null): boolean {
  const el =
    target instanceof Element ? target : target instanceof Node ? target.parentElement : null;
  if (!el) return true;
  return Boolean(el.closest(BLOCKED_ZONE_DRAG_SELECTOR));
}

function hitTestZone(
  x: number,
  y: number,
  draggingId: string,
): { zone: Zone; before?: string } | null {
  const els = document.elementsFromPoint(x, y);
  let zone: Zone | null = null;
  let before: string | undefined;
  for (const el of els) {
    if (!before) {
      const itemEl = el.closest('[data-zone-item]');
      const itemId = itemEl?.getAttribute('data-zone-item');
      if (itemId && itemId !== draggingId) {
        before = itemId;
      }
    }
    if (!zone) {
      const zoneEl = el.closest('[data-ui="player-zone"]');
      if (zoneEl) {
        zone = readZone(zoneEl);
      }
    }
    if (zone && before) break;
  }
  return zone ? { zone, before } : null;
}

export const PlayerZoneBoard = memo(function PlayerZoneBoard({
  surface,
  children,
}: {
  surface: PlayerSurface;
  children: ReactNode;
}) {
  const caps = useCapabilities();
  const dragEnabled = caps.desktop_layout;
  const [dragging, setDragging] = useState<string | null>(null);
  const [overZone, setOverZone] = useState<Zone | null>(null);
  const sessionRef = useRef<{
    id: string;
    startX: number;
    startY: number;
    active: boolean;
    target: { zone: Zone; before?: string } | null;
  } | null>(null);

  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => () => cleanupRef.current?.(), []);

  const beginPointerDrag = useCallback(
    (id: string, event: ReactPointerEvent<HTMLElement>) => {
      if (!dragEnabled || event.button !== 0) return;
      if (shouldIgnoreZoneDragTarget(event.target)) return;
      cleanupRef.current?.();

      const session = {
        id,
        startX: event.clientX,
        startY: event.clientY,
        active: false,
        target: null as { zone: Zone; before?: string } | null,
      };
      sessionRef.current = session;

      const onMove = (e: PointerEvent) => {
        const cur = sessionRef.current;
        if (!cur) return;
        if (!cur.active) {
          if (Math.hypot(e.clientX - cur.startX, e.clientY - cur.startY) < DRAG_THRESHOLD_PX) {
            return;
          }
          cur.active = true;
          setDragging(cur.id);
        }
        const hit = hitTestZone(e.clientX, e.clientY, cur.id);
        cur.target = hit;
        setOverZone(hit?.zone ?? null);
      };

      const finish = (applyDrop: boolean) => {
        cleanupRef.current?.();
        const cur = sessionRef.current;
        sessionRef.current = null;
        setDragging(null);
        setOverZone(null);

        if (cur?.active) {
          const blockClick = (ev: MouseEvent) => {
            ev.preventDefault();
            ev.stopPropagation();
          };
          window.addEventListener('click', blockClick, { capture: true, once: true });
          window.setTimeout(
            () => window.removeEventListener('click', blockClick, { capture: true }),
            120,
          );

          if (applyDrop && cur.target && cur.id !== cur.target.before) {
            void rpc('ui.appearance_layout_place', {
              scope: surface,
              id: cur.id,
              zone: cur.target.zone,
              before: cur.target.before,
            }).catch(() => {});
          }
        }
      };

      const onUp = () => finish(true);
      const onCancel = () => finish(false);
      const onKeyDown = (e: KeyboardEvent) => {
        if (e.key === 'Escape') finish(false);
      };

      window.addEventListener('pointermove', onMove, { passive: true });
      window.addEventListener('pointerup', onUp);
      window.addEventListener('pointercancel', onCancel);
      window.addEventListener('keydown', onKeyDown);

      cleanupRef.current = () => {
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', onUp);
        window.removeEventListener('pointercancel', onCancel);
        window.removeEventListener('keydown', onKeyDown);
        cleanupRef.current = null;
      };
    },
    [surface, dragEnabled],
  );

  const value = useMemo(
    () => ({ surface, dragging, overZone, beginPointerDrag }),
    [surface, dragging, overZone, beginPointerDrag],
  );

  return <BoardCtx.Provider value={value}>{children}</BoardCtx.Provider>;
});

export const PlayerZone = memo(function PlayerZone({
  surface,
  zone,
  className,
  onContextMenu,
}: {
  surface: PlayerSurface;
  zone: Zone;
  className: string;
  onContextMenu?: MouseEventHandler;
}) {
  const board = useContext(BoardCtx);
  const mobile = useMobileUi();
  const allIds = useSlice(
    'ui.layouts',
    (l) => (surface === 'deck' ? l?.deck.zones[zone] : l?.player.zones[zone]) ?? EMPTY,
    sameIds,
  );
  const ids = mobile ? allIds.filter((id) => id !== 'volume' && id !== 'mic') : allIds;

  const dragging = board?.dragging ?? null;
  if (ids.length === 0 && !dragging) return null;
  const dropState = dragging ? (board?.overZone === zone ? 'over' : 'open') : undefined;

  return (
    <div
      data-ui="player-zone"
      data-zone={zone}
      data-drop={dropState}
      onContextMenu={onContextMenu}
      className={className}
    >
      {ids.map((id) => (
        <div
          key={id}
          data-zone-item={id}
          data-lifted={dragging === id ? 'true' : undefined}
          className="zone-item"
          onPointerDownCapture={(e) => board?.beginPointerDrag(id, e)}
        >
          {renderPlayerButton(id)}
        </div>
      ))}
      {ids.length === 0 && <span aria-hidden="true" className="zone-slot" />}
    </div>
  );
});

export const PlayerTransportRow = memo(function PlayerTransportRow({
  surface,
}: {
  surface: PlayerSurface;
}) {
  const t = useT();
  return (
    <div className="npb-transport" data-ui="player-transport">
      <PlayerZone surface={surface} zone="before" className="npb-near" />
      <IconButton
        variant="ghost"
        size="md"
        round
        aria-label={t('prev')}
        title={t('prev')}
        className="npb-btn"
        icon={<PrevIcon size={17} />}
        onClick={() => void rpc('player.prev').catch(() => {})}
      />
      <PlayPauseBtn />
      <IconButton
        variant="ghost"
        size="md"
        round
        aria-label={t('next')}
        title={t('next')}
        className="npb-btn"
        icon={<NextIcon size={17} />}
        onClick={() => void rpc('player.next').catch(() => {})}
      />
      <PlayerZone surface={surface} zone="after" className="npb-near" />
    </div>
  );
});
