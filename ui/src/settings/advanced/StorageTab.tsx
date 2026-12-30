import { memo } from 'react';
import { rpc, useCapabilities, useSlice } from '../../core';
import type { CacheClearKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  DatabaseIcon,
  DownloadIcon,
  GaugeIcon,
  LoaderIcon,
  Meter,
  Switch,
  TrashIcon,
  useFormatBytes,
} from '../../ui';
import { DesktopOnly } from '../DesktopOnly';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsInfo,
  SettingsRow,
} from '../primitives';
import { AudioLimitSlider, ImageLimitSlider, VideoLimitSlider } from './CacheLimitSliders';
import { SoundForgeCard } from './SoundForgeCard';
import { StorageLocationCard } from './StorageLocationCard';
import './AdvancedCards.css';

const CACHE_SHADES = [1, 0.62, 0.38, 0.2] as const;

const CacheUsageBar = memo(function CacheUsageBar() {
  const audio = useSlice('ui.settings_storage', (s) => s?.audio_bytes ?? 0);
  const liked = useSlice('ui.settings_storage', (s) => s?.liked_bytes ?? 0);
  const images = useSlice('ui.settings_storage', (s) => s?.image_bytes ?? 0);
  const video = useSlice('ui.settings_storage', (s) => s?.video_bytes ?? 0);
  const sizes = [audio, liked, images, video];
  const total = audio + liked + images + video;

  return (
    <SettingsBlock>
      <div className="set-usage-bar" aria-hidden="true">
        {total > 0 &&
          sizes.map((bytes, idx) =>
            bytes > 0 ? (
              <span
                key={idx}
                className="set-usage-seg"
                style={{ flexGrow: bytes / total, opacity: CACHE_SHADES[idx] }}
              />
            ) : null,
          )}
      </div>
    </SettingsBlock>
  );
});

const CacheLikesRow = memo(function CacheLikesRow() {
  const t = useT();
  const active = useSlice('cache.bulk', (b) => (b?.active?.scope === 'likes' ? b.active : null));
  const starting = useSlice('ui.settings_actions', (a) => a?.cache_likes_starting ?? false);
  const busyErr = useSlice('ui.settings_actions', (a) => Boolean(a?.cache_likes_error));

  const start = () => {
    if (starting) return;
    void rpc('ui.settings_start_cache_likes').catch(() => {});
  };

  if (active) {
    const pct = active.total > 0 ? Math.min(1, active.done / active.total) : 0;
    return (
      <SettingsRow
        title={t('stCacheLikes')}
        desc={
          active.total > 0
            ? t('stCacheLikesProgress', { done: active.done, total: active.total })
            : t('stCacheLikesStarting')
        }
        value={
          active.failed > 0 ? (
            <SettingsChip tone="bad">
              {t('stCacheLikesFailed', { count: active.failed })}
            </SettingsChip>
          ) : undefined
        }
        stacked
      >
        <div className="set-inline-row" style={{ gap: 10 }}>
          <div style={{ flex: 1, minWidth: 120 }}>
            <Meter value={pct} tone="accent" />
          </div>
          <SettingsButton
            tone="quiet"
            label={t('cancel')}
            onClick={() => void rpc('cache.bulk_cancel').catch(() => {})}
          />
        </div>
      </SettingsRow>
    );
  }

  return (
    <SettingsRow
      title={t('stCacheLikes')}
      desc={busyErr ? t('offBulkBusy') : t('stCacheLikesDesc')}
    >
      <SettingsButton
        icon={<DownloadIcon size={13} />}
        label={t('stCacheLikesStart')}
        disabled={starting}
        onClick={start}
      />
    </SettingsRow>
  );
});

const HoverPreloadRow = memo(function HoverPreloadRow() {
  const t = useT();
  const hoverPreload = useSlice('settings.core', (s) => s?.hover_preload ?? true);
  const cacheOff = useSlice('settings.core', (s) => (s?.audio_cache_limit_mb ?? 1024) < 0);
  return (
    <SettingsRow title={t('stCacheHoverPreload')} desc={t('stCacheHoverPreloadDesc')}>
      <Switch
        checked={hoverPreload && !cacheOff}
        disabled={cacheOff}
        label={t('stCacheHoverPreload')}
        onChange={(next) => void rpc('settings.patch', { hover_preload: next }).catch(() => {})}
      />
    </SettingsRow>
  );
});

const CacheCard = memo(function CacheCard() {
  const t = useT();
  const formatBytes = useFormatBytes();
  const audioBytes = useSlice('ui.settings_storage', (s) => s?.audio_bytes ?? 0);
  const likedBytes = useSlice('ui.settings_storage', (s) => s?.liked_bytes ?? 0);
  const imageBytes = useSlice('ui.settings_storage', (s) => s?.image_bytes ?? 0);
  const videoBytes = useSlice('ui.settings_storage', (s) => s?.video_bytes ?? 0);
  const totalBytes = useSlice('ui.settings_storage', (s) => s?.total_bytes ?? 0);
  const clearing = useSlice('ui.settings_actions', (a) => a?.cache_clearing ?? null);

  const clear = (kind: CacheClearKind) => {
    if (clearing !== null) return;
    void rpc('ui.settings_clear_cache', { kind }).catch(() => {});
  };

  const rows: ReadonlyArray<{
    kind: CacheClearKind;
    title: string;
    bytes: number;
    shade: number;
    info?: string;
  }> = [
    { kind: 'audio', title: t('stCacheAudio'), bytes: audioBytes, shade: CACHE_SHADES[0] },
    {
      kind: 'liked',
      title: t('stCacheLiked'),
      bytes: likedBytes,
      shade: CACHE_SHADES[1],
      info: t('stCacheLikedHint'),
    },
    {
      kind: 'images',
      title: t('stCacheImages'),
      bytes: imageBytes,
      shade: CACHE_SHADES[2],
    },
    {
      kind: 'video',
      title: t('stCacheVideo'),
      bytes: videoBytes,
      shade: CACHE_SHADES[3],
    },
  ];

  return (
    <>
      <SettingsCard
        title={t('stCacheTitle')}
        icon={<DatabaseIcon size={17} />}
        action={<SettingsChip>{t('stCacheTotal', { size: formatBytes(totalBytes) })}</SettingsChip>}
      >
        <CacheUsageBar />
        {rows.map((row) => {
          const isClearing = clearing === row.kind;
          return (
            <div key={row.kind} data-ui="settings-row" className="set-row set-cache-row">
              <span
                className="set-cache-row__dot"
                style={{ opacity: row.shade }}
                aria-hidden="true"
              />
              <span className="set-cache-row__name">
                <span className="set-truncate">{row.title}</span>
                {row.info && <SettingsInfo text={row.info} />}
              </span>
              <span className="set-cache-row__size">{formatBytes(row.bytes)}</span>
              <button
                type="button"
                className="set-btn set-cache-row__btn"
                data-tone="erase"
                disabled={clearing !== null || row.bytes === 0}
                title={t('stCacheClear')}
                aria-label={`${t('stCacheClear')}: ${row.title}`}
                onClick={() => clear(row.kind)}
              >
                {isClearing ? (
                  <LoaderIcon size={15} className="ap-spin" />
                ) : (
                  <TrashIcon size={15} />
                )}
              </button>
            </div>
          );
        })}
        <CacheLikesRow />
        <HoverPreloadRow />
      </SettingsCard>
      <SettingsCard title={t('stCacheLimits')} icon={<GaugeIcon size={17} />}>
        <AudioLimitSlider />
        <ImageLimitSlider />
        <VideoLimitSlider />
      </SettingsCard>
    </>
  );
});

export const StorageTab = memo(function StorageTab() {
  const caps = useCapabilities();
  return (
    <>
      <CacheCard />
      <DesktopOnly>{caps.desktop_layout && <StorageLocationCard />}</DesktopOnly>
      <SoundForgeCard />
    </>
  );
});
