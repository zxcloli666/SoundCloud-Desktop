import {
  createContext,
  type MouseEventHandler,
  memo,
  type ReactNode,
  useCallback,
  useContext,
  useMemo,
  useState,
} from 'react';
import { rpc, useSlice } from '../core';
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
  startDrag: (id: string) => void;
  hoverZone: (zone: Zone) => void;
  endDrag: () => void;
  drop: (zone: Zone, before?: string) => void;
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

export const PlayerZoneBoard = memo(function PlayerZoneBoard({
  surface,
  children,
}: {
  surface: PlayerSurface;
  children: ReactNode;
}) {
  const [dragging, setDragging] = useState<string | null>(null);
  const [overZone, setOverZone] = useState<Zone | null>(null);

  const startDrag = useCallback((id: string) => setDragging(id), []);
  const hoverZone = useCallback((zone: Zone) => setOverZone(zone), []);
  const endDrag = useCallback(() => {
    setDragging(null);
    setOverZone(null);
  }, []);
  const drop = useCallback(
    (zone: Zone, before?: string) => {
      setDragging((current) => {
        if (current && current !== before) {
          void rpc('ui.appearance_layout_place', {
            scope: surface,
            id: current,
            zone,
            before,
          }).catch(() => {});
        }
        return null;
      });
      setOverZone(null);
    },
    [surface],
  );

  const value = useMemo(
    () => ({ surface, dragging, overZone, startDrag, hoverZone, endDrag, drop }),
    [surface, dragging, overZone, startDrag, hoverZone, endDrag, drop],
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
      data-zone={zone}
      data-drop={dropState}
      onContextMenu={onContextMenu}
      className={className}
      onDragOver={(e) => {
        if (!dragging) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = 'move';
        board?.hoverZone(zone);
      }}
      onDrop={(e) => {
        if (!dragging) return;
        e.preventDefault();
        board?.drop(zone);
      }}
    >
      {ids.map((id) => (
        <div
          key={id}
          draggable
          data-lifted={dragging === id ? 'true' : undefined}
          className="zone-item"
          onDragStart={(e) => {
            e.dataTransfer.effectAllowed = 'move';
            e.dataTransfer.setData('text/plain', id);
            board?.startDrag(id);
          }}
          onDragOver={(e) => {
            if (!dragging || dragging === id) return;
            e.preventDefault();
            e.stopPropagation();
            board?.hoverZone(zone);
          }}
          onDrop={(e) => {
            if (!dragging) return;
            e.preventDefault();
            e.stopPropagation();
            board?.drop(zone, id);
          }}
          onDragEnd={() => board?.endDrag()}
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
