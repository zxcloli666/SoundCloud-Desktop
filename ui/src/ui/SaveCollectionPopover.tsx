import { memo, type RefObject, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ExportEffects, ExportFormat } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { ExportEffectsToggle, useCurrentExportEffects } from './ExportPopover';
import { FolderInputIcon } from './Icons';
import { Menu } from './Menu';
import { CacheSection, type SaveSliceKey } from './SaveCollectionCache';
import { ActionTile, ProgressCard } from './SaveCollectionProgress';

const FORMATS: ReadonlyArray<ExportFormat> = ['m4a', 'mp3'];

export type { SaveSliceKey };

type ExportProgressSlice = {
  preparing: boolean;
  cancelling: boolean;
  done: number;
  total: number;
  failed: number;
  skipped: number;
};

const sameExportProgress = (a: ExportProgressSlice, b: ExportProgressSlice) =>
  a.preparing === b.preparing &&
  a.cancelling === b.cancelling &&
  a.done === b.done &&
  a.total === b.total &&
  a.failed === b.failed &&
  a.skipped === b.skipped;

type ExportIdleSlice = {
  busy: boolean;
  total: number;
  format: ExportFormat;
  mp3Supported: boolean;
};

const sameExportIdle = (a: ExportIdleSlice, b: ExportIdleSlice) =>
  a.busy === b.busy &&
  a.total === b.total &&
  a.format === b.format &&
  a.mp3Supported === b.mp3Supported;

const ExportProgressLeaf = memo(function ExportProgressLeaf({
  sliceKey,
  onCancel,
}: {
  sliceKey: SaveSliceKey;
  onCancel: () => void;
}) {
  const t = useT();
  const state = useSlice(
    sliceKey,
    (s): ExportProgressSlice => ({
      preparing: s?.export_preparing ?? false,
      cancelling: s?.export_cancelling ?? false,
      done: s?.export_done ?? 0,
      total: s?.export_total ?? 0,
      failed: s?.export_failed ?? 0,
      skipped: s?.export_skipped ?? 0,
    }),
    sameExportProgress,
  );
  const label = state.cancelling
    ? t('saveExportStopping')
    : state.preparing
      ? t('saveCachePreparing')
      : t('saveExportProgress');
  return (
    <ProgressCard
      label={label}
      done={state.done}
      total={state.total}
      failed={state.failed}
      skipped={state.skipped}
      onCancel={state.cancelling ? undefined : onCancel}
    />
  );
});

const ExportIdleSection = memo(function ExportIdleSection({
  sliceKey,
  onClose,
  onStart,
}: {
  sliceKey: SaveSliceKey;
  onClose: () => void;
  onStart: (format: ExportFormat, effects?: ExportEffects) => void;
}) {
  const t = useT();
  const [applyEffects, setApplyEffects] = useState(false);
  const currentEffects = useCurrentExportEffects();
  const state = useSlice(
    sliceKey,
    (s): ExportIdleSlice => ({
      busy: s?.export_busy ?? false,
      total: s?.total ?? 0,
      format: s?.export_format ?? 'm4a',
      mp3Supported: s?.mp3_supported ?? false,
    }),
    sameExportIdle,
  );
  const setFormat = useCallback((format: ExportFormat) => {
    void rpc('ui.collection_set_export_format', { format }).catch(() => {});
  }, []);
  const handleStart = useCallback(() => {
    onClose();
    onStart(state.format, applyEffects && currentEffects ? currentEffects : undefined);
  }, [applyEffects, currentEffects, onClose, onStart, state.format]);

  return (
    <div className="ui-save-export">
      <ActionTile
        icon={<FolderInputIcon size={15} />}
        title={t('saveExportTitle')}
        subtitle={t('saveExportSub', { format: state.format.toUpperCase() })}
        footnote={state.format === 'm4a' ? t('saveFormatHintM4a') : t('saveFormatHintMp3')}
        hint={state.busy ? t('saveBusyHint') : undefined}
        disabled={state.busy || state.total === 0}
        onClick={handleStart}
      />
      <div className="ui-save-fmt">
        <span className="ui-save-fmt__label">{t('saveFormat')}</span>
        <div className="ui-save-fmt__seg">
          {FORMATS.map((f) => {
            const disabled = f === 'mp3' && !state.mp3Supported;
            const activeFmt = state.format === f;
            return (
              <button
                key={f}
                type="button"
                disabled={disabled}
                onClick={() => setFormat(f)}
                title={
                  disabled
                    ? t('saveMp3Unavailable')
                    : f === 'm4a'
                      ? t('saveFormatHintM4a')
                      : t('saveFormatHintMp3')
                }
                className={activeFmt ? 'ui-save-fmt__btn is-active' : 'ui-save-fmt__btn'}
              >
                {f}
              </button>
            );
          })}
        </div>
      </div>
      <ExportEffectsToggle checked={applyEffects} onChange={setApplyEffects} />
    </div>
  );
});

const ExportSection = memo(function ExportSection({
  sliceKey,
  onClose,
  onStart,
  onCancel,
}: {
  sliceKey: SaveSliceKey;
  onClose: () => void;
  onStart: (format: ExportFormat, effects?: ExportEffects) => void;
  onCancel: () => void;
}) {
  const active = useSlice(sliceKey, (s) => s?.export_active ?? false);
  if (active) {
    return (
      <ProfileScope id="save-export-progress">
        <ExportProgressLeaf sliceKey={sliceKey} onCancel={onCancel} />
      </ProfileScope>
    );
  }
  return (
    <ProfileScope id="save-export-tile">
      <ExportIdleSection sliceKey={sliceKey} onClose={onClose} onStart={onStart} />
    </ProfileScope>
  );
});

export const SavePopover = memo(function SavePopover({
  sliceKey,
  anchorRef,
  onClose,
  onCacheStart,
  onCacheCancel,
  onExportStart,
  onExportCancel,
}: {
  sliceKey: SaveSliceKey;
  anchorRef: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onCacheStart: () => void;
  onCacheCancel: () => void;
  onExportStart: (format: ExportFormat, effects?: ExportEffects) => void;
  onExportCancel: () => void;
}) {
  const t = useT();
  const title = useSlice(sliceKey, (s) => s?.title ?? null);
  if (title === null) return null;

  return (
    <Menu
      open
      anchorRef={anchorRef}
      align="center"
      offset={10}
      width={320}
      ariaLabel={t('saveMenuLabel')}
      onClose={onClose}
      className="ui-save-pop"
    >
      <div className="ui-save-pop__head">
        <div className="ui-save-pop__kicker">{t('saveKicker')}</div>
        <div className="ui-save-pop__title">{title}</div>
      </div>
      <div className="ui-save-pop__body">
        <ProfileScope id="save-cache-section">
          <CacheSection sliceKey={sliceKey} onStart={onCacheStart} onCancel={onCacheCancel} />
        </ProfileScope>
        <div className="ui-save-pop__sep" />
        <ProfileScope id="save-export-section">
          <ExportSection
            sliceKey={sliceKey}
            onClose={onClose}
            onStart={onExportStart}
            onCancel={onExportCancel}
          />
        </ProfileScope>
      </div>
    </Menu>
  );
});
