import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { LoaderIcon } from '../ui';

const MB = 1024 * 1024;

function toMb(bytes: number): string {
  return (bytes / MB).toFixed(1);
}

type ProgressSnap = {
  kind: 'downloading' | 'verifying' | 'installing' | 'ready';
  done: number;
  total: number | null;
};

function sameSnap(a: ProgressSnap, b: ProgressSnap): boolean {
  return a.kind === b.kind && a.done === b.done && a.total === b.total;
}

export const InstallProgress = memo(function InstallProgress() {
  const t = useT();
  const snap = useSlice(
    'updater.status',
    (u): ProgressSnap => {
      const p = u?.phase;
      if (p?.name === 'downloading') {
        return { kind: 'downloading', done: p.done, total: p.total };
      }
      if (p?.name === 'verifying') return { kind: 'verifying', done: 0, total: null };
      if (p?.name === 'ready') return { kind: 'ready', done: 0, total: null };
      return { kind: 'installing', done: 0, total: null };
    },
    sameSnap,
  );

  const downloading = snap.kind === 'downloading';
  const cancellable = downloading || snap.kind === 'verifying';
  const ratio = !downloading ? 1 : snap.total ? Math.min(snap.done / snap.total, 1) : 0;
  const percent = Math.round(ratio * 100);
  const labelKey =
    snap.kind === 'downloading'
      ? 'upDownloading'
      : snap.kind === 'verifying'
        ? 'upVerifying'
        : snap.kind === 'ready'
          ? 'upRestarting'
          : 'upInstalling';
  const sizeLabel = snap.total
    ? t('upProgressMb', { done: toMb(snap.done), total: toMb(snap.total) })
    : t('upProgressMbUnknown', { done: toMb(snap.done) });

  return (
    <div className="up-pad" aria-live="polite">
      <div className="up-prog">
        <div className="up-prog__top">
          <div className="up-prog__label">
            <span style={{ color: 'var(--color-accent)', flexShrink: 0 }}>
              <LoaderIcon size={13} className="kc-spin" />
            </span>
            <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
              {t(labelKey)}
            </span>
          </div>
          {downloading && <span className="up-prog__pct">{snap.total ? `${percent}%` : ''}</span>}
        </div>

        <div
          className="up-prog__track"
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent}
        >
          <div
            className={downloading && !snap.total ? 'up-prog__fill is-indet' : 'up-prog__fill'}
            style={!downloading || snap.total ? { width: `${percent}%` } : undefined}
          />
        </div>

        {(downloading || cancellable) && (
          <div className="up-prog__foot">
            <p className="up-prog__mb">{downloading ? sizeLabel : ''}</p>
            {cancellable && (
              <button
                type="button"
                onClick={() => void rpc('updater.cancel').catch(() => {})}
                className="up-prog__cancel"
              >
                {t('upCancel')}
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  );
});
