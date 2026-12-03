import { memo, type RefObject, useRef, useState } from 'react';
import { useSlice } from '../core';
import type { CollectionSaveView, ExportFormat } from '../core/gen/rpc';
import { useT } from '../i18n';
import { formatBytes } from './clock';
import { ArrowDownToLineIcon, CheckIcon, FolderInputIcon, LockIcon } from './Icons';
import { Menu } from './Menu';
import { ProgressCard, ProgressRing } from './SaveCollectionProgress';
import './SaveCollectionMenu.css';
import './SaveCollectionProgress.css';

const LARGE_COLLECTION = 300;
const FORMATS: ReadonlyArray<ExportFormat> = ['m4a', 'mp3'];

export type SaveSliceKey = 'ui.playlist_save' | 'ui.album_save';

function triggerSignature(view: CollectionSaveView | undefined): string {
  if (!view) return 'none';
  if (view.caching) return `cache:${view.cacheDone}:${view.cacheTotal}`;
  if (view.exportActive) return `export:${view.exportDone}:${view.exportTotal}`;
  if (view.total > 0 && view.saved >= view.total) return 'done:0:0';
  return 'idle:0:0';
}

const SavePopover = memo(function SavePopover({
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
  onExportStart: (format: ExportFormat) => void;
  onExportCancel: () => void;
}) {
  const t = useT();
  const view = useSlice(sliceKey, (s) => s);
  const [format, setFormat] = useState<ExportFormat>('m4a');
  if (!view) return null;

  const complete = view.total > 0 && view.saved >= view.total;
  const partial = view.saved > 0 && !complete;
  const tracksText = t('plTracksCount', { count: view.total });
  const exportLabel = view.exportCancelling
    ? t('saveExportStopping')
    : view.exportPreparing
      ? t('saveCachePreparing')
      : t('saveExportProgress');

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
        <div className="ui-save-pop__title">{view.title}</div>
      </div>

      <div className="ui-save-pop__body">
        {view.caching ? (
          <ProgressCard
            label={view.cacheTotal > 0 ? t('saveCacheProgress') : t('saveCachePreparing')}
            done={view.cacheDone}
            total={view.cacheTotal}
            failed={view.cacheFailed}
            onCancel={onCacheCancel}
          />
        ) : (
          <button
            type="button"
            disabled={view.cacheBusy || view.total === 0}
            onClick={onCacheStart}
            className="ui-save-tile"
          >
            <span className={complete ? 'ui-save-tile__ic is-accent' : 'ui-save-tile__ic'}>
              {complete ? <CheckIcon size={15} /> : <ArrowDownToLineIcon size={15} />}
            </span>
            <span className="ui-save-tile__info">
              <span className="ui-save-tile__top">
                <span className="ui-save-tile__title">
                  {complete
                    ? t('saveCacheAllSaved')
                    : partial
                      ? t('saveCacheResume')
                      : t('saveCacheTitle')}
                </span>
                {partial && (
                  <span className="ui-save-tile__badge">
                    {view.saved}/{view.total}
                  </span>
                )}
              </span>
              <span className="ui-save-tile__sub">
                {complete
                  ? t('saveCacheSavedSub', { tracks: tracksText })
                  : t('saveCacheSub', {
                      tracks: tracksText,
                      size: formatBytes(view.estimatedBytes),
                    })}
              </span>
              <span className="ui-save-tile__foot">
                <LockIcon size={10} />
                {t('saveCacheProtected')}
              </span>
              {view.cacheBusy ? (
                <span className="ui-save-tile__hint">{t('saveBusyHint')}</span>
              ) : !complete && view.total > LARGE_COLLECTION ? (
                <span className="ui-save-tile__hint">{t('saveLargeHint')}</span>
              ) : null}
            </span>
          </button>
        )}

        <div className="ui-save-pop__sep" />

        {view.exportActive ? (
          <ProgressCard
            label={exportLabel}
            done={view.exportDone}
            total={view.exportTotal}
            failed={view.exportFailed}
            onCancel={view.exportCancelling ? undefined : onExportCancel}
          />
        ) : (
          <div className="ui-save-export">
            <button
              type="button"
              disabled={view.exportBusy || view.total === 0}
              onClick={() => {
                onClose();
                onExportStart(format);
              }}
              className="ui-save-tile"
            >
              <span className="ui-save-tile__ic">
                <FolderInputIcon size={15} />
              </span>
              <span className="ui-save-tile__info">
                <span className="ui-save-tile__title">{t('saveExportTitle')}</span>
                <span className="ui-save-tile__sub">
                  {t('saveExportSub', { format: format.toUpperCase() })}
                </span>
                <span className="ui-save-tile__foot">
                  {format === 'm4a' ? t('saveFormatHintM4a') : t('saveFormatHintMp3')}
                </span>
                {view.exportBusy && <span className="ui-save-tile__hint">{t('saveBusyHint')}</span>}
              </span>
            </button>

            <div className="ui-save-fmt">
              <span className="ui-save-fmt__label">{t('saveFormat')}</span>
              <div className="ui-save-fmt__seg">
                {FORMATS.map((f) => {
                  const disabled = f === 'mp3' && !view.mp3Supported;
                  const activeFmt = format === f;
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
          </div>
        )}
      </div>
    </Menu>
  );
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
  onExportStart: (format: ExportFormat) => void;
  onExportCancel: () => void;
}) {
  const t = useT();
  const sig = useSlice(sliceKey, triggerSignature);
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);

  if (sig === 'none') return null;

  const [mode, doneStr, totalStr] = sig.split(':');
  const done = Number(doneStr);
  const total = Number(totalStr);
  const active = mode === 'cache' || mode === 'export';
  const complete = mode === 'done';
  const lit = active || complete;
  const pct = active && total > 0 ? done / total : 0;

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
          {active && <ProgressRing value={pct} size={variant === 'rail' ? 34 : 28} />}
          {complete && !active ? <CheckIcon size={15} /> : <ArrowDownToLineIcon size={15} />}
        </span>
        {variant === 'pill' && (
          <span>{active && total > 0 ? `${done} / ${total}` : t('savePillLabel')}</span>
        )}
      </button>

      {open && (
        <SavePopover
          sliceKey={sliceKey}
          anchorRef={btnRef}
          onClose={() => setOpen(false)}
          onCacheStart={onCacheStart}
          onCacheCancel={onCacheCancel}
          onExportStart={onExportStart}
          onExportCancel={onExportCancel}
        />
      )}
    </>
  );
});
