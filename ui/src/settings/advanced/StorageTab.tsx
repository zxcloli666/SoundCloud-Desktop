import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { CpuIcon, DatabaseIcon, FolderIcon, formatBytes, Meter, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
} from '../primitives';

const AUDIO_STEPS = [-1, 1024, 2048, 3072, 4096, 5120, 6144, 7168, 8192, 0] as const;
const MEDIA_STEPS = [256, 512, 1024, 2048, 4096, 0] as const;

function stepIndex(steps: readonly number[], value: number): number {
  const idx = steps.indexOf(value);
  return idx >= 0 ? idx : 2;
}

function formatLimit(mb: number, unlimited: string): string {
  if (mb < 0) return 'Off';
  if (mb === 0) return unlimited;
  return mb >= 1024 ? `${(mb / 1024).toFixed(0)} GB` : `${mb} MB`;
}

const CacheCard = memo(function CacheCard() {
  const t = useT();
  const storage = useSlice('ui.settings_storage', (s) => s);
  const bulk = useSlice('cache.bulk', (b) => b?.active ?? null);
  const hoverPreload = useSlice('settings.core', (s) => s?.hoverPreload ?? true);
  const audioLimit = useSlice('settings.core', (s) => s?.audioCacheLimitMB ?? 1024);
  const imageLimit = useSlice('settings.core', (s) => s?.imageCacheLimitMB ?? 1024);
  const videoLimit = useSlice('settings.core', (s) => s?.videoCacheLimitMB ?? 1024);

  const clear = (
    method: 'cache.clear' | 'cache.clear_liked' | 'image_cache.clear' | 'video.cache_clear',
  ) => {
    void rpc(method)
      .then(() => rpc('ui.settings_storage_refresh'))
      .catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stCacheTitle')}
      icon={<DatabaseIcon size={17} />}
      action={<SettingsChip>{formatBytes(storage?.totalBytes ?? 0)}</SettingsChip>}
    >
      <SettingsRow title={t('stCacheAudio')} value={formatBytes(storage?.audioBytes ?? 0)}>
        <SettingsButton
          tone="quiet"
          label={t('stCacheClear')}
          onClick={() => clear('cache.clear')}
        />
      </SettingsRow>
      <SettingsRow title={t('stCacheLiked')} value={formatBytes(storage?.likedBytes ?? 0)}>
        <SettingsButton
          tone="quiet"
          label={t('stCacheClear')}
          onClick={() => clear('cache.clear_liked')}
        />
      </SettingsRow>
      <SettingsRow title={t('stCacheImages')} value={formatBytes(storage?.imageBytes ?? 0)}>
        <SettingsButton
          tone="quiet"
          label={t('stCacheClear')}
          onClick={() => clear('image_cache.clear')}
        />
      </SettingsRow>
      <SettingsRow title={t('stCacheVideo')} value={formatBytes(storage?.videoBytes ?? 0)}>
        <SettingsButton
          tone="quiet"
          label={t('stCacheClear')}
          onClick={() => clear('video.cache_clear')}
        />
      </SettingsRow>

      {bulk && bulk.total > 0 && (
        <SettingsBlock>
          <div
            className="set-inline-row"
            style={{ justifyContent: 'space-between', marginBottom: 6 }}
          >
            <span className="set-muted">
              {bulk.done} / {bulk.total}
            </span>
            <SettingsButton
              tone="quiet"
              label={t('sndSleepCancel')}
              onClick={() => void rpc('cache.bulk_cancel').catch(() => {})}
            />
          </div>
          <Meter value={bulk.done / bulk.total} tone="accent" />
        </SettingsBlock>
      )}

      <SettingsRow title={t('stCacheHoverPreload')} desc={t('stCacheHoverPreloadDesc')}>
        <Switch
          checked={hoverPreload}
          disabled={audioLimit < 0}
          label={t('stCacheHoverPreload')}
          onChange={(next) => void rpc('settings.patch', { hoverPreload: next }).catch(() => {})}
        />
      </SettingsRow>

      <SettingsRow
        title={t('stCacheAudioLimit')}
        value={<SettingsChip>{formatLimit(audioLimit, t('stCacheUnlimited'))}</SettingsChip>}
        stacked
      >
        <SettingsRange
          value={stepIndex(AUDIO_STEPS, audioLimit)}
          min={0}
          max={AUDIO_STEPS.length - 1}
          step={1}
          ariaLabel={t('stCacheAudioLimit')}
          onChange={(idx) => {
            const next = AUDIO_STEPS[idx] ?? 1024;
            void rpc('settings.patch', { audioCacheLimitMB: next })
              .then(() => rpc('cache.enforce_limit', { limitMb: next }))
              .catch(() => {});
          }}
        />
      </SettingsRow>

      <SettingsRow
        title={t('stCacheImageLimit')}
        value={<SettingsChip>{formatLimit(imageLimit, t('stCacheUnlimited'))}</SettingsChip>}
        stacked
      >
        <SettingsRange
          value={stepIndex(MEDIA_STEPS, imageLimit)}
          min={0}
          max={MEDIA_STEPS.length - 1}
          step={1}
          ariaLabel={t('stCacheImageLimit')}
          onChange={(idx) => {
            const next = MEDIA_STEPS[idx] ?? 1024;
            void rpc('settings.patch', { imageCacheLimitMB: next })
              .then(() => rpc('image_cache.enforce_limit', { limitMb: next }))
              .catch(() => {});
          }}
        />
      </SettingsRow>

      <SettingsRow
        title={t('stCacheVideoLimit')}
        value={<SettingsChip>{formatLimit(videoLimit, t('stCacheUnlimited'))}</SettingsChip>}
        stacked
      >
        <SettingsRange
          value={stepIndex(MEDIA_STEPS, videoLimit)}
          min={0}
          max={MEDIA_STEPS.length - 1}
          step={1}
          ariaLabel={t('stCacheVideoLimit')}
          onChange={(idx) => {
            const next = MEDIA_STEPS[idx] ?? 1024;
            void rpc('settings.patch', { videoCacheLimitMB: next })
              .then(() => rpc('video.cache_enforce_limit', { limitMb: next }))
              .catch(() => {});
          }}
        />
      </SettingsRow>
    </SettingsCard>
  );
});

const StorageLocationCard = memo(function StorageLocationCard() {
  const t = useT();
  const loc = useSlice('storage.location', (s) => s);

  const pickAndMove = () => {
    void rpc('storage.pick_folder', null)
      .then((folder) => {
        if (!folder) return;
        return rpc('storage.relocate', { target: folder.targetPath, moveFiles: true });
      })
      .catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stStorageLocTitle')}
      desc={t('stStorageLocDesc')}
      icon={<FolderIcon size={17} />}
      action={
        <SettingsChip>
          {loc?.isDefault === false ? t('stStorageCustom') : t('stStorageDefault')}
        </SettingsChip>
      }
    >
      <SettingsRow title={loc?.path ?? ''} stacked>
        <div className="set-inline-row">
          <SettingsButton
            icon={<FolderIcon size={13} />}
            label={t('stStorageLocOpen')}
            onClick={() => void rpc('storage.open_folder').catch(() => {})}
          />
          <SettingsButton label={t('stStorageLocChange')} onClick={pickAndMove} />
          {loc?.isDefault === false && (
            <SettingsButton
              tone="quiet"
              label={t('stStorageLocReset')}
              onClick={() =>
                void rpc('storage.relocate', { target: null, moveFiles: true }).catch(() => {})
              }
            />
          )}
        </div>
      </SettingsRow>
    </SettingsCard>
  );
});

const SoundForgeCard = memo(function SoundForgeCard() {
  const t = useT();
  const tr = useSlice('ui.settings_storage', (s) => s?.transcode);

  return (
    <SettingsCard title={t('stForgeTitle')} desc={t('stForgeDesc')} icon={<CpuIcon size={17} />}>
      <SettingsBlock>
        <div className="set-grid-3">
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeIncoming')}</span>
            <strong>{tr?.incoming ?? 0}</strong>
            <span className="set-muted">{formatBytes(tr?.incomingBytes ?? 0)}</span>
          </div>
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeWorking')}</span>
            <strong>{tr?.transcoding ?? 0}</strong>
            <span className="set-muted">{tr?.ffmpeg ?? 'idle'}</span>
          </div>
          <div className="sound-manual-cell">
            <span className="set-muted">{t('stForgeClean')}</span>
            <strong>{tr?.clean ?? 0}</strong>
            <span className="set-muted">{formatBytes(tr?.cleanBytes ?? 0)}</span>
          </div>
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});

export const StorageTab = memo(function StorageTab() {
  return (
    <>
      <CacheCard />
      <StorageLocationCard />
      <SoundForgeCard />
    </>
  );
});
