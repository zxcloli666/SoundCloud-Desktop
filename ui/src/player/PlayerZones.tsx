import {
  createContext,
  type MouseEventHandler,
  memo,
  type ReactNode,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useContext,
  useMemo,
  useState,
} from 'react';
import { rpc, useSlice } from '../core';
import type { Zone } from '../core/gen/rpc';
import { useT } from '../i18n';
import { IconButton, NextIcon, PrevIcon } from '../ui';
import { usePointerReorder } from '../ui/usePointerReorder';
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

function sameIds(a: readonly string[], b: readonly string[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

export function hitTestZone(
  el: Element | null,
  surface: PlayerSurface,
  id: string,
): { zone: Zone; before?: string } | null {
  const container = el?.closest('[data-ui="player-zone"]');
  if (!container || container.getAttribute('data-surface') !== surface) return null;
  const zone = container.getAttribute('data-zone');
  if (
    zone !== 'left' &&
    zone !== 'right' &&
    zone !== 'before' &&
    zone !== 'after' &&
    !(surface === 'deck' && zone === 'title')
  )
    return null;
  const before = el?.closest('[data-zone-item]')?.getAttribute('data-zone-item') ?? undefined;
  return before === id ? null : { zone, before };
}

export const PlayerZoneBoard = memo(function PlayerZoneBoard({
  surface,
  children,
}: {
  surface: PlayerSurface;
  children: ReactNode;
}) {
  const [dragging, setDragging] = useState<string | null>(null);
  const [overZone, setOverZone] = useState<Zone | null>(null);
  const begin = usePointerReorder();
  const beginPointerDrag = useCallback(
    (id: string, event: ReactPointerEvent<HTMLElement>) => {
      const hit = (e: PointerEvent) =>
        hitTestZone(document.elementFromPoint(e.clientX, e.clientY), surface, id);
      begin(event, {
        over(e) {
          setDragging(id);
          setOverZone(hit(e)?.zone ?? null);
        },
        end(e) {
          setDragging(null);
          setOverZone(null);
          const target = e && hit(e);
          if (target)
            void rpc('ui.appearance_layout_place', { scope: surface, id, ...target }).catch(
              () => {},
            );
        },
      });
    },
    [surface, begin],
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
  const ids = useSlice(
    'ui.layouts',
    (l) => (surface === 'deck' ? l?.deck.zones[zone] : l?.player.zones[zone]) ?? EMPTY,
    sameIds,
  );

  const dragging = board?.dragging ?? null;
  if (ids.length === 0 && !dragging) return null;
  const dropState = dragging ? (board?.overZone === zone ? 'over' : 'open') : undefined;

  return (
    <div
      data-ui="player-zone"
      data-surface={surface}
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
