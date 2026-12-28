import {
  memo,
  type PointerEvent as ReactPointerEvent,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { rpc, useSlice } from '../../core';
import type { SurfaceItemView, Zone } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { EyeIcon, EyeOffIcon, GripIcon, NextIcon, PlayIcon, PrevIcon } from '../../ui';
import { SettingsSegmented } from '../primitives';
import { RowIconButton } from './LayoutList';
import { layoutItemMeta } from './layoutItems';

export type PlayerSurface = 'player' | 'deck';

const DRAG_THRESHOLD_PX = 5;

const ZONE_LABELS: Record<Zone, MessageKey> = {
  title: 'apZoneTitle',
  left: 'apZoneLeft',
  before: 'apZoneBefore',
  after: 'apZoneAfter',
  right: 'apZoneRight',
};

const SURFACE_ZONES: Record<PlayerSurface, readonly Zone[]> = {
  player: ['left', 'before', 'after', 'right'],
  deck: ['title', 'left', 'before', 'after', 'right'],
};

function readPlacementZone(el: Element | null): Zone | null {
  const raw = el?.getAttribute('data-placement-zone');
  if (raw === 'title' || raw === 'left' || raw === 'before' || raw === 'after' || raw === 'right') {
    return raw;
  }
  return null;
}

function hitTestPlacement(
  x: number,
  y: number,
  draggingId: string,
): { zone: Zone; before?: string } | null {
  const els = document.elementsFromPoint(x, y);
  let zone: Zone | null = null;
  let before: string | undefined;
  for (const el of els) {
    if (!before) {
      const itemEl = el.closest('[data-placement-item]');
      const itemId = itemEl?.getAttribute('data-placement-item');
      if (itemId && itemId !== draggingId) {
        before = itemId;
      }
    }
    if (!zone) {
      const zoneEl = el.closest('[data-placement-zone]');
      if (zoneEl) {
        zone = readPlacementZone(zoneEl);
      }
    }
    if (zone && before) break;
  }
  return zone ? { zone, before } : null;
}

function TransportChip() {
  const t = useT();
  return (
    <div className="ap-zone-core" data-zone="core">
      <div className="ap-zone-chip" title={t('apZoneFixed')} aria-label={t('apZoneFixed')}>
        <PrevIcon size={13} />
        <span className="ap-zone-play">
          <PlayIcon size={12} />
        </span>
        <NextIcon size={13} />
      </div>
    </div>
  );
}

export const PlacementEditor = memo(function PlacementEditor({
  surface,
  onSurface,
}: {
  surface: PlayerSurface;
  onSurface: (next: PlayerSurface) => void;
}) {
  const t = useT();
  const layout = useSlice('ui.layouts', (l) => (surface === 'deck' ? l?.deck : l?.player));
  const [dragging, setDragging] = useState<string | null>(null);
  const [overZone, setOverZone] = useState<Zone | null>(null);
  const [overItem, setOverItem] = useState<string | null>(null);
  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => () => cleanupRef.current?.(), []);

  const byId = useMemo(() => {
    const map = new Map<string, SurfaceItemView>();
    for (const entry of layout?.entries ?? []) map.set(entry.id, entry);
    return map;
  }, [layout]);

  const zones = SURFACE_ZONES[surface];
  const allZones = layout?.all_zones;

  const place = useCallback(
    (id: string, zone: Zone, before?: string) => {
      void rpc('ui.appearance_layout_place', { scope: surface, id, zone, before }).catch(() => {});
    },
    [surface],
  );

  const toggle = useCallback(
    (id: string) => {
      void rpc('ui.appearance_layout_toggle', { scope: surface, id }).catch(() => {});
    },
    [surface],
  );

  const startPointerDrag = useCallback(
    (id: string, event: ReactPointerEvent<HTMLDivElement>) => {
      if (event.button !== 0) return;
      const target =
        event.target instanceof Element
          ? event.target
          : event.target instanceof Node
            ? event.target.parentElement
            : null;
      if (target?.closest('button, a, input, [data-no-drag]')) return;

      cleanupRef.current?.();
      const startX = event.clientX;
      const startY = event.clientY;
      let active = false;
      let hit: { zone: Zone; before?: string } | null = null;
      const prevCursor = document.body.style.cursor;

      const onMove = (e: PointerEvent) => {
        if (!active) {
          if (Math.hypot(e.clientX - startX, e.clientY - startY) < DRAG_THRESHOLD_PX) return;
          active = true;
          setDragging(id);
          document.body.style.cursor = 'grabbing';
          window.getSelection()?.removeAllRanges();
        }
        hit = hitTestPlacement(e.clientX, e.clientY, id);
        setOverZone(hit?.zone ?? null);
        setOverItem(hit?.before ?? null);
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

        if (commit && hit && id !== hit.before) {
          place(id, hit.zone, hit.before);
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
        if (active) {
          document.body.style.cursor = prevCursor;
          setDragging(null);
          setOverZone(null);
          setOverItem(null);
        }
        cleanupRef.current = null;
      };
    },
    [place],
  );

  const idsOf = (zone: Zone): readonly string[] => {
    if (!allZones) return [];
    return allZones[zone] ?? [];
  };

  const renderZone = (zone: Zone) => {
    const ids = idsOf(zone);
    const drop = dragging ? (overZone === zone ? 'over' : 'open') : undefined;
    return (
      <section
        key={zone}
        data-zone={zone}
        data-placement-zone={zone}
        className={zone === 'title' ? 'ap-zone-cell--wide' : undefined}
      >
        <h4 className="ap-zone-head">{t(ZONE_LABELS[zone])}</h4>
        <div className="ap-zone-list" data-drop={drop}>
          {ids.map((id) => {
            const entry = byId.get(id);
            if (!entry) return null;
            const meta = layoutItemMeta(surface, id);
            const isDrag = dragging === id;
            const isOver = overItem === id && dragging !== null && dragging !== id;
            const cls = isDrag
              ? 'ap-list-row is-dragging'
              : isOver
                ? 'ap-list-row is-over'
                : 'ap-list-row';
            return (
              <div
                key={id}
                data-placement-item={id}
                className={cls}
                onPointerDown={(e) => startPointerDrag(id, e)}
              >
                <span className="ap-list-grip" aria-label={t('apLayoutDrag')}>
                  <GripIcon size={14} />
                </span>
                <span className={entry.hidden ? 'ap-list-icon is-dim' : 'ap-list-icon'}>
                  {meta.icon}
                </span>
                <div className="ap-list-text">
                  <div className={entry.hidden ? 'ap-list-title is-dim' : 'ap-list-title'}>
                    {t(meta.label)}
                  </div>
                </div>
                <RowIconButton
                  label={entry.hidden ? t('apLayoutShow') : t('apLayoutHide')}
                  active={!entry.hidden}
                  onClick={() => toggle(id)}
                >
                  {entry.hidden ? <EyeOffIcon size={15} /> : <EyeIcon size={15} />}
                </RowIconButton>
              </div>
            );
          })}
          {ids.length === 0 && <div aria-hidden="true" className="ap-zone-empty" />}
        </div>
      </section>
    );
  };

  return (
    <div data-ui="settings-row" className="set-row ap-stack" style={{ padding: '12px 0' }}>
      <div className="ap-row-between">
        <div className="ap-subhead">{t('apLayoutPlacement')}</div>
        <SettingsSegmented
          value={surface}
          onChange={onSurface}
          options={[
            { id: 'player', label: t('apLayoutBar') },
            { id: 'deck', label: t('stLayoutDeck') },
          ]}
        />
      </div>
      <div data-ui="player-zones" data-surface={surface} className="ap-zone-map">
        {zones.includes('title') && renderZone('title')}
        {renderZone('left')}
        {renderZone('right')}
        <TransportChip />
        {renderZone('before')}
        {renderZone('after')}
      </div>
    </div>
  );
});
