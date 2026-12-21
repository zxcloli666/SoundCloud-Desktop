import { memo, useMemo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { SurfaceItemView, Zone } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { EyeIcon, EyeOffIcon, GripIcon, NextIcon, PlayIcon, PrevIcon } from '../../ui';
import { SettingsSegmented } from '../primitives';
import { RowIconButton } from './LayoutList';
import { layoutItemMeta } from './layoutItems';

export type PlayerSurface = 'player' | 'deck';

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

  const byId = useMemo(() => {
    const map = new Map<string, SurfaceItemView>();
    for (const entry of layout?.entries ?? []) map.set(entry.id, entry);
    return map;
  }, [layout]);

  const zones = SURFACE_ZONES[surface];
  const allZones = layout?.all_zones;

  const place = (id: string, zone: Zone, before?: string) => {
    void rpc('ui.appearance_layout_place', { scope: surface, id, zone, before }).catch(() => {});
  };

  const toggle = (id: string) => {
    void rpc('ui.appearance_layout_toggle', { scope: surface, id }).catch(() => {});
  };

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
        className={zone === 'title' ? 'ap-zone-cell--wide' : undefined}
      >
        <h4 className="ap-zone-head">{t(ZONE_LABELS[zone])}</h4>
        <div
          className="ap-zone-list"
          data-drop={drop}
          onDragOver={(e) => {
            if (!dragging) return;
            e.preventDefault();
            e.dataTransfer.dropEffect = 'move';
            if (overZone !== zone) setOverZone(zone);
          }}
          onDrop={(e) => {
            e.preventDefault();
            const from = dragging ?? e.dataTransfer.getData('text/plain');
            setDragging(null);
            setOverZone(null);
            setOverItem(null);
            if (from) place(from, zone);
          }}
        >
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
                draggable
                data-drag-ignore-controls=""
                className={cls}
                onDragStart={(e) => {
                  e.dataTransfer.effectAllowed = 'move';
                  e.dataTransfer.setData('text/plain', id);
                  setDragging(id);
                }}
                onDragOver={(e) => {
                  if (!dragging || dragging === id) return;
                  e.preventDefault();
                  e.stopPropagation();
                  if (overZone !== zone) setOverZone(zone);
                  if (overItem !== id) setOverItem(id);
                }}
                onDrop={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  const from = dragging ?? e.dataTransfer.getData('text/plain');
                  setDragging(null);
                  setOverZone(null);
                  setOverItem(null);
                  if (from && from !== id) place(from, zone, id);
                }}
                onDragEnd={() => {
                  setDragging(null);
                  setOverZone(null);
                  setOverItem(null);
                }}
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
