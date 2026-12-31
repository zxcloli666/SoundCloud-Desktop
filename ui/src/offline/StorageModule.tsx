import { memo, useCallback, useEffect, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ExportEffects, ExportFormat } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  ArrowDownToLineIcon,
  CheckIcon,
  ChevronDownIcon,
  CloseIcon,
  ExportPopover,
  FolderInputIcon,
  LockIcon,
  Menu,
  MenuItem,
  TrashIcon,
  useFormatBytes,
} from '../ui';
import './StorageModule.css';
import './StorageCta.css';

const LIMIT_OPTIONS = [-1, 1024, 2048, 4096, 8192, 0] as const;
const CONFIRM_MS = 4000;

const CacheLikesCta = memo(function CacheLikesCta({ remaining }: { remaining: number }) {
  const t = useT();
  const active = useSlice('cache.bulk', (b) => (b?.active?.scope === 'likes' ? b.active : null));
  const [busyErr, setBusyErr] = useState(false);

  const caching = active !== null;

  const onStart = useCallback(() => {
    setBusyErr(false);
    void rpc('ui.offline_start_cache_likes').catch(() => setBusyErr(true));
  }, []);

  const onCancel = useCallback(() => {
    void rpc('cache.bulk_cancel').catch(() => {});
  }, []);

  if (!caching) {
    if (remaining === 0) {
      return (
        <div className="off-cta-done">
          <CheckIcon size={13} />
          <span>{t('offLikesAllCached')}</span>
        </div>
      );
    }
    return (
      <>
        <button type="button" onClick={onStart} className="off-cta-btn">
          <ArrowDownToLineIcon size={13} />
          <span className="off-cta-btn__txt">{t('offCtaCacheLikes')}</span>
          <span className="off-cta-btn__num">{remaining}</span>
        </button>
        {busyErr && <div className="off-store__err">{t('offBulkBusy')}</div>}
      </>
    );
  }

  const pct = active.total > 0 ? Math.min(1, active.done / active.total) : 0;
  return (
    <div>
      <div className="off-cta-run">
        <span className="off-cta-run__fill" style={{ transform: `scaleX(${pct})` }} />
        <span className="off-cta-run__sheen off-anim" aria-hidden="true" />
        <span className="off-cta-run__lbl">
          <span className="off-cta-run__dot off-anim" />
          <span>{active.total > 0 ? t('offCtaCaching') : t('offCtaStarting')}</span>
        </span>
        <span className="off-cta-run__num">
          {active.done} / {active.total}
        </span>
        <button
          type="button"
          onClick={onCancel}
          aria-label={t('cancel')}
          className="off-cta-run__cancel"
        >
          <CloseIcon size={11} />
        </button>
      </div>
      {active.failed > 0 && (
        <div className="off-cta-fail">
          <span>{t('offCtaPhase')}</span>
          <span className="off-cta-fail__bad">{t('offFailedCount', { count: active.failed })}</span>
        </div>
      )}
    </div>
  );
});

export const StorageModule = memo(function StorageModule() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const storage = useSlice('ui.offline_storage', (s) => s);
  const [confirmClear, setConfirmClear] = useState(false);
  const [limitOpen, setLimitOpen] = useState(false);
  const [exportOpen, setExportOpen] = useState(false);
  const limitBtnRef = useRef<HTMLButtonElement | null>(null);
  const exportBtnRef = useRef<HTMLButtonElement | null>(null);

  const onExportCached = useCallback(
    (format: ExportFormat, effects?: ExportEffects) => {
      void rpc('ui.offline_export_cached', {
        format,
        effects,
        dialog: { title: t('savePickFolder') },
      }).catch(() => {});
    },
    [t],
  );

  useEffect(() => {
    if (!confirmClear) return;
    const id = window.setTimeout(() => setConfirmClear(false), CONFIRM_MS);
    return () => window.clearTimeout(id);
  }, [confirmClear]);

  const totalBytes = storage?.total_bytes ?? 0;
  const likedBytes = storage?.liked_bytes ?? 0;
  const cacheBytes = storage?.cache_bytes ?? 0;
  const fileCount = storage?.file_count ?? 0;
  const likedCount = storage?.liked_count ?? 0;
  const likedCachedCount = storage?.liked_cached_count ?? 0;
  const limitMb = storage?.limit_mb ?? 1024;
  const clearing = storage?.clearing ?? false;
  const error = storage?.error ?? null;

  const limitBytes = limitMb > 0 ? limitMb * 1024 * 1024 : null;
  const denom = Math.max(limitBytes ?? totalBytes, 1);
  const likedPct = Math.min(100, (likedBytes / denom) * 100);
  const cachePct = Math.min(100 - likedPct, (cacheBytes / denom) * 100);
  const freeBytes = limitBytes !== null ? Math.max(0, limitBytes - totalBytes) : null;
  const coveragePct = likedCount > 0 ? likedCachedCount / likedCount : 0;

  const formatLimitOption = (mb: number) => {
    if (mb < 0) return t('offLimitOff');
    if (mb === 0) return t('offLimitUnlimited');
    return formatBytes(mb * 1024 * 1024);
  };

  const onClearClick = useCallback(() => {
    if (!confirmClear) {
      setConfirmClear(true);
      return;
    }
    setConfirmClear(false);
    void rpc('ui.offline_clear_cache', { liked: false }).catch(() => {});
  }, [confirmClear]);

  return (
    <div className="off-store">
      <div className="off-store__top">
        <span className="off-store__kicker">{t('offStoreTitle')}</span>
        <div className="off-store__actions">
          <span className="off-store__count">{t('offFileCount', { count: fileCount })}</span>
          <button
            ref={limitBtnRef}
            type="button"
            onClick={() => setLimitOpen((v) => !v)}
            className="off-store__mini-btn"
          >
            <span>{formatLimitOption(limitMb)}</span>
            <ChevronDownIcon size={10} />
          </button>
          <button
            ref={exportBtnRef}
            type="button"
            disabled={fileCount === 0}
            onClick={() => setExportOpen((v) => !v)}
            className="off-store__mini-btn"
            data-ui="offline-export-cached"
          >
            <FolderInputIcon size={10} />
            <span>{t('offExportCached')}</span>
          </button>
          <button
            type="button"
            disabled={clearing || cacheBytes === 0}
            onClick={onClearClick}
            className={confirmClear ? 'off-store__mini-btn is-danger' : 'off-store__mini-btn'}
          >
            <TrashIcon size={10} />
            <span>{confirmClear ? t('offClearCacheConfirm') : t('offClearCache')}</span>
          </button>
        </div>
      </div>

      <ExportPopover
        open={exportOpen}
        anchorRef={exportBtnRef}
        title={t('offExportCached')}
        onClose={() => setExportOpen(false)}
        onExport={onExportCached}
      />

      <Menu
        open={limitOpen}
        anchorRef={limitBtnRef}
        align="end"
        width={168}
        onClose={() => setLimitOpen(false)}
      >
        {LIMIT_OPTIONS.map((mb) => (
          <MenuItem
            key={mb}
            label={formatLimitOption(mb)}
            active={limitMb === mb}
            right={limitMb === mb ? <CheckIcon size={12} /> : undefined}
            onClick={() => {
              setLimitOpen(false);
              void rpc('ui.offline_set_limit', { limit_mb: mb }).catch(() => {});
            }}
          />
        ))}
      </Menu>

      <div className="off-store__headline">
        <span className="off-store__bytes">{formatBytes(totalBytes)}</span>
        <span className="off-store__limit">
          {limitMb < 0
            ? t('offStoreCacheOff')
            : limitBytes !== null
              ? t('offStoreOfLimit', { limit: formatBytes(limitBytes) })
              : t('offStoreNoLimit')}
        </span>
      </div>

      <div className="off-store__bar">
        <span className="off-store__bar-liked" style={{ width: `${likedPct}%` }}>
          <span className="off-store__bar-hatch" />
        </span>
        <span
          className="off-store__bar-cache"
          style={{ left: `${likedPct}%`, width: `${cachePct}%` }}
        />
        <span className="off-store__bar-ticks" />
      </div>

      <div className="off-store__legend">
        <span className="off-store__legend-item">
          <LockIcon size={10} />
          <span>{t('offLegendLikes', { size: formatBytes(likedBytes) })}</span>
        </span>
        <span className="off-store__legend-item">
          <span className="off-store__swatch" />
          <span>{t('offLegendCache', { size: formatBytes(cacheBytes) })}</span>
        </span>
        {freeBytes !== null && (
          <span className="off-store__free">
            {t('offLegendFree', { size: formatBytes(freeBytes) })}
          </span>
        )}
      </div>

      {error && (
        <div className="off-store__err">
          {error === 'clear_cache_failed' ? t('offErrorClearCache') : t('offErrorLoad')}
        </div>
      )}

      {likedCount > 0 && (
        <div className="off-store__cov">
          <div className="off-store__cov-head">
            <span className="off-store__cov-lbl">{t('offLikesCoverage')}</span>
            <span className="off-store__cov-num">
              {likedCachedCount} <span>{t('offCoverageOf', { total: likedCount })}</span>
            </span>
          </div>
          <div className="off-store__cov-bar">
            <span className="off-store__cov-fill" style={{ transform: `scaleX(${coveragePct})` }} />
          </div>
          <CacheLikesCta remaining={Math.max(0, likedCount - likedCachedCount)} />
        </div>
      )}
    </div>
  );
});
