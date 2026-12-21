import { type KeyboardEvent, memo, type PointerEvent, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackColumnId, TrackColumns } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { type MessageKey, useT } from '../i18n';
import './TrackColumns.css';

export const TRACK_COLUMN_MIN = 40;
export const TRACK_COLUMN_MAX = 160;
const STEP = 8;

export const TRACK_COLUMN_DEFAULTS: Record<TrackColumnId, number> = {
  plays: 64,
  likes: 56,
  size: 88,
  time: 64,
};

const LABEL_KEY: Record<TrackColumnId, MessageKey> = {
  plays: 'libColPlays',
  likes: 'libColLikes',
  size: 'offListWeight',
  time: 'offListTime',
};

const IDS: ReadonlyArray<TrackColumnId> = ['plays', 'likes', 'size', 'time'];

function clampWidth(n: number): number {
  return Math.round(Math.max(TRACK_COLUMN_MIN, Math.min(TRACK_COLUMN_MAX, n)));
}

function readCurrentWidth(id: TrackColumnId, fallback: number): number {
  if (typeof document === 'undefined') return fallback;
  const raw = document.documentElement.style.getPropertyValue(`--col-${id}`);
  const parsed = Number.parseFloat(raw);
  return Number.isFinite(parsed) ? clampWidth(parsed) : fallback;
}

function applyColumnVar(id: TrackColumnId, width: number) {
  if (typeof document === 'undefined') return;
  const prop = `--col-${id}`;
  const value = `${clampWidth(width)}px`;
  const style = document.documentElement.style;
  const current = style.getPropertyValue(prop);
  if (current === value) return;
  if (!current && width === TRACK_COLUMN_DEFAULTS[id]) return;
  style.setProperty(prop, value);
}

function sameColumns(a: TrackColumns | undefined, b: TrackColumns | undefined): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.plays === b.plays && a.likes === b.likes && a.size === b.size && a.time === b.time;
}

export const TrackColumnsSync = memo(function TrackColumnsSync() {
  const cols = useSlice('settings.desktop', (s) => s?.track_columns, sameColumns);

  useEffect(() => {
    for (const id of IDS) {
      const val = cols?.[id] ?? TRACK_COLUMN_DEFAULTS[id];
      applyColumnVar(id, val);
    }
  }, [cols]);

  return null;
});

export const ColumnHandle = memo(function ColumnHandle({ id }: { id: TrackColumnId }) {
  const t = useT();
  const stored = useSlice(
    'settings.desktop',
    (s) => s?.track_columns?.[id] ?? TRACK_COLUMN_DEFAULTS[id],
  );

  const commit = useCallback(
    (width: number | null) => {
      const next = width === null ? TRACK_COLUMN_DEFAULTS[id] : clampWidth(width);
      applyColumnVar(id, next);
      void rpc('settings.desktop_set_track_column', {
        id,
        width: width === null ? null : next,
      }).catch(() => {});
    },
    [id],
  );

  const onPointerDown = useCallback(
    (event: PointerEvent<HTMLDivElement>) => {
      if (event.button !== 0) return;
      event.preventDefault();
      event.stopPropagation();
      const target = event.currentTarget;
      try {
        target.setPointerCapture(event.pointerId);
      } catch {}
      target.dataset.dragging = 'true';
      const startX = event.clientX;
      const startWidth = readCurrentWidth(id, stored);
      let latest = startWidth;

      const onMove = (move: globalThis.PointerEvent) => {
        latest = clampWidth(startWidth + startX - move.clientX);
        applyColumnVar(id, latest);
        target.setAttribute('aria-valuenow', String(latest));
      };

      const onEnd = () => {
        delete target.dataset.dragging;
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', onEnd);
        window.removeEventListener('pointercancel', onEnd);
        if (latest !== stored) commit(latest);
      };

      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onEnd);
      window.addEventListener('pointercancel', onEnd);
    },
    [commit, id, stored],
  );

  const onDoubleClick = useCallback(
    (event: React.MouseEvent<HTMLDivElement>) => {
      event.preventDefault();
      event.stopPropagation();
      commit(null);
    },
    [commit],
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLDivElement>) => {
      if (event.key === 'ArrowLeft') {
        event.preventDefault();
        commit(readCurrentWidth(id, stored) + STEP);
      } else if (event.key === 'ArrowRight') {
        event.preventDefault();
        commit(readCurrentWidth(id, stored) - STEP);
      } else if (event.key === 'Home') {
        event.preventDefault();
        commit(null);
      }
    },
    [commit, id, stored],
  );

  return (
    <ProfileScope id="column-handle">
      <div
        role="separator"
        data-ui="column-handle"
        data-col={id}
        aria-orientation="vertical"
        aria-valuemin={TRACK_COLUMN_MIN}
        aria-valuemax={TRACK_COLUMN_MAX}
        aria-valuenow={stored}
        aria-label={t(LABEL_KEY[id])}
        title={t('colResizeHint')}
        tabIndex={0}
        onPointerDown={onPointerDown}
        onDoubleClick={onDoubleClick}
        onKeyDown={onKeyDown}
        className="ui-col-handle"
      >
        <span className="ui-col-handle__bar" aria-hidden="true" />
      </div>
    </ProfileScope>
  );
});
