import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import {
  AlertCircleIcon,
  Button,
  CheckIcon,
  CpuIcon,
  DownloadIcon,
  IconButton,
  LaptopIcon,
  Meter,
  SparklesIcon,
  TrashIcon,
  useFormatBytes,
} from '../ui';
import {
  jobErrorKey,
  modelErrorKey,
  sameAlignJob,
  sameAlignJobError,
  sameAlignModel,
} from './lyricsSyncError';

export const LyricsSyncLocalCard = memo(function LyricsSyncLocalCard({ urn }: { urn: string }) {
  const t = useT();
  const formatBytes = useFormatBytes();
  const model = useSlice('lyrics_align.model', (m) => m, sameAlignModel);
  const active = useSlice('lyrics_align.jobs', (j) => j?.active ?? null, sameAlignJob);
  const queuedHere = useSlice('lyrics_align.jobs', (j) => j?.queued.includes(urn) ?? false);
  const jobError = useSlice(
    'lyrics_align.jobs',
    (j) => (j?.last_error?.urn === urn ? j.last_error : null),
    sameAlignJobError,
  );

  const state = model?.state ?? 'missing';
  const sizeBytes = model?.size_bytes ?? 0;
  const doneBytes = model?.done_bytes ?? 0;
  const modelPct = model?.percent ?? 0;
  const sizeLabel = sizeBytes > 0 ? formatBytes(sizeBytes) : '...';

  const activeHere = active?.urn === urn;
  const otherBusy = Boolean(active && active.urn !== urn);

  const phaseLabel =
    active?.phase === 'loading_audio'
      ? t('lySyncPhaseAudio')
      : active?.phase === 'saving'
        ? t('lySyncPhaseSave')
        : t('lySyncPhaseAlign');

  const download = () => {
    void rpc('lyrics_align.model_download', { auto_start_urn: urn }).catch(() => {});
  };

  const start = () => {
    void rpc('lyrics_align.start', { urn }).catch(() => {});
  };

  return (
    <section
      data-ui="lyrics-sync-option"
      data-mode="local"
      data-state={activeHere ? 'aligning' : state}
      className="ly-sync-card"
    >
      <div className="ly-sync-card__head">
        <span className="ly-sync-card__icon">
          <LaptopIcon size={16} />
        </span>
        <span className="ly-sync-card__title">{t('lySyncLocalTitle')}</span>
        {state === 'ready' ? (
          <span className="ly-sync-badge is-ok">
            <CheckIcon size={10} />
            <span>{t('lySyncLocalReady')}</span>
          </span>
        ) : (
          <span className="ly-sync-badge">{t('lySyncLocalFree')}</span>
        )}
      </div>

      <div data-ui="lyrics-sync-warning" className="ly-sync-warn">
        <span className="ly-sync-warn__icon" aria-hidden="true">
          {state === 'ready' ? <CpuIcon size={14} /> : <AlertCircleIcon size={14} />}
        </span>
        <span>
          {state === 'ready'
            ? t('lySyncLocalCpuWarn')
            : t('lySyncLocalModelWarn', { size: sizeLabel })}
        </span>
      </div>

      {model?.error && (
        <div className="ly-sync-err" role="alert">
          <AlertCircleIcon size={14} />
          <span>{t(modelErrorKey(model.error))}</span>
        </div>
      )}

      {!model?.error && jobError && (
        <div className="ly-sync-err" role="alert">
          <AlertCircleIcon size={14} />
          <span>{t(jobErrorKey(jobError.kind))}</span>
        </div>
      )}

      {state === 'downloading' && (
        <div className="ly-sync-prog">
          <div className="ly-sync-prog__top">
            <span>{modelPct}%</span>
            <span>
              {formatBytes(doneBytes)} / {sizeLabel}
            </span>
          </div>
          <Meter value={modelPct / 100} tone="accent" size="md" label={t('activityLyricsModel')} />
          <p className="ly-sync-hint">{t('lySyncDownloadingBg')}</p>
        </div>
      )}

      {state === 'partial' && (
        <div className="ly-sync-prog">
          <div className="ly-sync-prog__top">
            <span>{modelPct}%</span>
            <span>
              {formatBytes(doneBytes)} / {sizeLabel}
            </span>
          </div>
          <Meter value={modelPct / 100} tone="warn" size="md" label={t('activityLyricsModel')} />
        </div>
      )}

      {state === 'ready' && activeHere && active && (
        <div className="ly-sync-prog">
          <div className="ly-sync-prog__top">
            <span>{phaseLabel}</span>
            {active.phase !== 'loading_audio' && <span>{active.percent}%</span>}
          </div>
          <Meter
            value={active.percent / 100}
            indeterminate={active.phase === 'loading_audio'}
            tone="accent"
            size="md"
            label={phaseLabel}
          />
        </div>
      )}

      {state === 'ready' && queuedHere && !activeHere && (
        <div className="ly-sync-prog">
          <div className="ly-sync-prog__top">
            <span>{t('lySyncQueued')}</span>
          </div>
          <Meter indeterminate tone="info" size="md" label={t('lySyncQueued')} />
        </div>
      )}

      {state === 'ready' && otherBusy && !queuedHere && (
        <p className="ly-sync-hint">{t('lySyncOtherBusy')}</p>
      )}

      <div className="ly-sync-card__foot">
        {state === 'missing' && (
          <Button
            variant="primary"
            size="md"
            className="ly-sync-card__btn"
            icon={<DownloadIcon size={13} />}
            onClick={download}
          >
            {t('lySyncDownloadModel', { size: sizeLabel })}
          </Button>
        )}

        {state === 'partial' && (
          <div className="ly-sync-card__row">
            <Button
              variant="primary"
              size="md"
              className="ly-sync-card__btn"
              icon={<DownloadIcon size={13} />}
              onClick={download}
            >
              {t('lySyncResumeModel')}
            </Button>
            <IconButton
              variant="ghost"
              size="sm"
              aria-label={t('stLyricsLocalModelDelete')}
              title={t('stLyricsLocalModelDelete')}
              icon={<TrashIcon size={13} />}
              onClick={() => void rpc('lyrics_align.model_delete').catch(() => {})}
            />
          </div>
        )}

        {state === 'corrupt' && (
          <Button
            variant="danger"
            size="md"
            className="ly-sync-card__btn"
            icon={<DownloadIcon size={13} />}
            onClick={download}
          >
            {t('lySyncRepairModel')}
          </Button>
        )}

        {state === 'downloading' && (
          <Button
            variant="ghost"
            size="md"
            className="ly-sync-card__btn"
            onClick={() => void rpc('lyrics_align.model_cancel').catch(() => {})}
          >
            {t('cancel')}
          </Button>
        )}

        {state === 'ready' && (activeHere || queuedHere) && (
          <Button
            variant="ghost"
            size="md"
            className="ly-sync-card__btn"
            onClick={() => void rpc('lyrics_align.cancel', { urn }).catch(() => {})}
          >
            {t('cancel')}
          </Button>
        )}

        {state === 'ready' && !activeHere && !queuedHere && (
          <Button
            variant="primary"
            size="md"
            className="ly-sync-card__btn"
            icon={<SparklesIcon size={13} />}
            onClick={start}
          >
            {otherBusy ? t('lySyncQueueLocal') : t('lySyncStartLocal')}
          </Button>
        )}
      </div>
    </section>
  );
});
