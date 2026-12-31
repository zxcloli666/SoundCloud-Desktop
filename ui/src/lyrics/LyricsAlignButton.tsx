import { type CSSProperties, memo } from 'react';
import { rpc, useCapabilities, useMobileUi, useSlice } from '../core';
import type { LyricsEntry } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CloseIcon, CpuIcon, DownloadIcon, LoaderIcon, SparklesIcon } from '../ui';
import { sameAlignJob, sameAlignLoad } from './lyricsSyncError';
import './LyricsAlignButton.css';

export const LyricsAlignButton = memo(function LyricsAlignButton({
  urn,
  entry,
  variant = 'bar',
}: {
  urn: string;
  entry: LyricsEntry;
  variant?: 'bar' | 'compact';
}) {
  const t = useT();
  const mobile = useMobileUi();
  const caps = useCapabilities();
  const iconSize = variant === 'compact' ? 12 : 13;

  const activeJob = useSlice(
    'lyrics_align.jobs',
    (j) => (j?.active?.urn === urn ? j.active : null),
    sameAlignJob,
  );
  const localQueued = useSlice('lyrics_align.jobs', (j) => j?.queued.includes(urn) ?? false);
  const pausedHighLoad = useSlice(
    'lyrics_align.jobs',
    (j) => j?.auto_paused_reason === 'high_load' && j.auto_paused_urn === urn,
  );
  const load = useSlice(
    'lyrics_align.jobs',
    (j) => (j?.auto_paused_reason === 'high_load' && j.auto_paused_urn === urn ? j.load : null),
    sameAlignLoad,
  );
  const modelState = useSlice('lyrics_align.model', (m) => m?.state ?? 'missing');
  const downloadPct = useSlice('lyrics_align.model', (m) =>
    m?.state === 'downloading' && m.pending_urn === urn ? m.percent : null,
  );
  const autoEnabled = useSlice('settings.desktop', (s) => s?.lyrics_local_autosync ?? true);

  const isPlain = entry.status === 'plain';
  const isLineOnly = entry.status === 'synced' && !entry.has_words;
  if (!isPlain && !isLineOnly) {
    return null;
  }
  if (mobile || !caps.lyrics_align) {
    return null;
  }

  const openDialog = () => {
    void rpc('ui.lyrics_sync_open', { urn }).catch(() => {});
  };

  if (activeJob) {
    const ratio =
      activeJob.phase === 'loading_audio' ? 0 : Math.max(0, Math.min(1, activeJob.percent / 100));
    const label =
      activeJob.phase === 'loading_audio'
        ? t('lySyncPhaseAudio')
        : activeJob.phase === 'saving'
          ? t('lySyncPhaseSave')
          : variant === 'bar'
            ? `${t('lySyncStageAlign')} · ${activeJob.percent}%`
            : `${activeJob.percent}%`;

    return (
      <span
        data-ui="lyrics-align"
        data-variant={variant}
        data-state="aligning"
        className={`ly-align-pill ly-align-pill--${variant} is-progress`}
        style={{ '--ly-sync-ratio': String(ratio) } as CSSProperties}
      >
        <button type="button" className="ly-align-pill__main" onClick={openDialog}>
          <LoaderIcon size={iconSize} className="ly-spin" />
          <span className="ly-align-pill__label">{label}</span>
        </button>
        <button
          type="button"
          className="ly-align-pill__cancel"
          aria-label={t('cancel')}
          title={t('cancel')}
          onClick={() => void rpc('lyrics_align.cancel', { urn }).catch(() => {})}
        >
          <CloseIcon size={9} />
        </button>
      </span>
    );
  }

  if (downloadPct !== null) {
    const ratio = Math.max(0, Math.min(1, downloadPct / 100));
    const downloadLabel =
      variant === 'bar' ? `${t('lySyncStageDownload')} · ${downloadPct}%` : `${downloadPct}%`;
    return (
      <span
        data-ui="lyrics-align"
        data-variant={variant}
        data-state="downloading"
        className={`ly-align-pill ly-align-pill--${variant} is-progress`}
        style={{ '--ly-sync-ratio': String(ratio) } as CSSProperties}
      >
        <button type="button" className="ly-align-pill__main" onClick={openDialog}>
          <DownloadIcon size={iconSize} />
          <span className="ly-align-pill__label">{downloadLabel}</span>
        </button>
        <button
          type="button"
          className="ly-align-pill__cancel"
          aria-label={t('cancel')}
          title={t('cancel')}
          onClick={() => void rpc('lyrics_align.model_cancel').catch(() => {})}
        >
          <CloseIcon size={9} />
        </button>
      </span>
    );
  }

  const serverQueued =
    isPlain && !entry.own && (entry.align_requesting || entry.align_status === 'queued');

  if (localQueued || serverQueued) {
    return (
      <button
        type="button"
        data-ui="lyrics-align"
        data-variant={variant}
        data-state="queued"
        onClick={openDialog}
        className={`ly-align-btn ly-align-btn--${variant} is-queued`}
      >
        <LoaderIcon size={iconSize} className="ly-spin" />
        <span>{t('lySyncQueued')}</span>
      </button>
    );
  }

  const showLoadChip = isPlain && autoEnabled && modelState === 'ready' && pausedHighLoad;
  const loadText = load
    ? load.gpu_percent !== null
      ? t('lySyncPausedCpuGpu', {
          cpu: Math.round(load.cpu_percent),
          gpu: Math.round(load.gpu_percent),
        })
      : t('lySyncPausedCpu', { cpu: Math.round(load.cpu_percent) })
    : null;
  const pausedTitle = loadText
    ? `${t('lySyncPausedLoadHint')} (${loadText})`
    : t('lySyncPausedLoadHint');

  return (
    <span className="ly-align-wrap">
      {showLoadChip && (
        <button
          type="button"
          data-ui="lyrics-align-paused"
          data-variant={variant}
          title={pausedTitle}
          onClick={openDialog}
          className={`ly-align-paused ly-align-paused--${variant}`}
        >
          <CpuIcon size={variant === 'compact' ? 11 : 12} />
          <span>{t('lySyncPausedLoad')}</span>
        </button>
      )}
      <button
        type="button"
        data-ui="lyrics-align"
        data-variant={variant}
        data-state="idle"
        onClick={openDialog}
        className={`ly-align-btn ly-align-btn--${variant}`}
      >
        <SparklesIcon size={iconSize} />
        <span>{isLineOnly ? t('lySyncWords') : t('lySync')}</span>
      </button>
    </span>
  );
});
