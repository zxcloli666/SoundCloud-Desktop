import { memo, useCallback, useRef, useState } from 'react';
import { useSlice } from '../core';
import type { CollectionSaveView, ExportEffects, ExportFormat } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { ArrowDownToLineIcon, CheckIcon } from './Icons';
import { SavePopover, type SaveSliceKey } from './SaveCollectionPopover';
import { ProgressRing } from './SaveCollectionProgress';
import './SaveCollectionMenu.css';
import './SaveCollectionProgress.css';

export type { SaveSliceKey };

type TriggerMode = 'none' | 'cache' | 'export' | 'done' | 'idle';

function selectTriggerMode(view: CollectionSaveView | undefined): TriggerMode {
  if (!view) return 'none';
  if (view.caching) return 'cache';
  if (view.export_active) return 'export';
  if (view.total > 0 && view.saved >= view.total) return 'done';
  return 'idle';
}

type Pair = { done: number; total: number };
const samePair = (a: Pair, b: Pair) => a.done === b.done && a.total === b.total;

function selectActivePair(view: CollectionSaveView | undefined): Pair {
  if (!view) return { done: 0, total: 0 };
  if (view.caching) return { done: view.cache_done, total: view.cache_total };
  if (view.export_active) return { done: view.export_done, total: view.export_total };
  return { done: 0, total: 0 };
}

const TriggerProgressRing = memo(function TriggerProgressRing({
  sliceKey,
  size,
}: {
  sliceKey: SaveSliceKey;
  size: number;
}) {
  const { done, total } = useSlice(sliceKey, selectActivePair, samePair);
  const pct = total > 0 ? done / total : 0;
  return <ProgressRing value={pct} size={size} />;
});

const TriggerPillText = memo(function TriggerPillText({
  sliceKey,
  active,
}: {
  sliceKey: SaveSliceKey;
  active: boolean;
}) {
  const t = useT();
  const { done, total } = useSlice(sliceKey, selectActivePair, samePair);
  return <span>{active && total > 0 ? `${done} / ${total}` : t('savePillLabel')}</span>;
});

export const SaveCollectionMenu = memo(function SaveCollectionMenu({
  sliceKey,
  variant,
  onCacheStart,
  onCacheCancel,
  onExportStart,
  onExportCancel,
}: {
  sliceKey: SaveSliceKey;
  variant: 'rail' | 'pill';
  onCacheStart: () => void;
  onCacheCancel: () => void;
  onExportStart: (format: ExportFormat, effects?: ExportEffects) => void;
  onExportCancel: () => void;
}) {
  const t = useT();
  const mode = useSlice(sliceKey, selectTriggerMode);
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const close = useCallback(() => setOpen(false), []);

  if (mode === 'none') return null;

  const active = mode === 'cache' || mode === 'export';
  const complete = mode === 'done';
  const lit = active || complete;

  const triggerLabel =
    mode === 'cache'
      ? t('saveCacheProgress')
      : mode === 'export'
        ? t('saveExportProgress')
        : complete
          ? t('saveCacheAllSaved')
          : t('saveMenuLabel');

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        data-ui="save-collection-trigger"
        title={triggerLabel}
        aria-label={triggerLabel}
        onClick={() => setOpen((prev) => !prev)}
        className={[
          variant === 'rail'
            ? 'ui-save-trig ui-save-trig--rail'
            : 'ui-save-trig ui-save-trig--pill',
          lit && 'is-lit',
        ]
          .filter(Boolean)
          .join(' ')}
      >
        <span className="ui-save-trig__icon">
          {active && (
            <ProfileScope id="save-trigger-ring">
              <TriggerProgressRing sliceKey={sliceKey} size={variant === 'rail' ? 34 : 28} />
            </ProfileScope>
          )}
          {complete && !active ? <CheckIcon size={15} /> : <ArrowDownToLineIcon size={15} />}
        </span>
        {variant === 'pill' && (
          <ProfileScope id="save-trigger-text">
            <TriggerPillText sliceKey={sliceKey} active={active} />
          </ProfileScope>
        )}
      </button>

      {open && (
        <SavePopover
          sliceKey={sliceKey}
          anchorRef={btnRef}
          onClose={close}
          onCacheStart={onCacheStart}
          onCacheCancel={onCacheCancel}
          onExportStart={onExportStart}
          onExportCancel={onExportCancel}
        />
      )}
    </>
  );
});
