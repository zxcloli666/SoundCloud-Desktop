import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { SettingsChip, SettingsRange, SettingsRow } from '../primitives';

const AUDIO_STEPS = [-1, 1024, 2048, 3072, 4096, 5120, 6144, 7168, 8192, 0] as const;
const MEDIA_STEPS = [256, 512, 1024, 2048, 4096, 0] as const;

function stepIndex(steps: readonly number[], value: number): number {
  const idx = steps.indexOf(value);
  return idx >= 0 ? idx : 2;
}

function formatLimit(mb: number, offLabel: string, unlimitedLabel: string): string {
  if (mb < 0) return offLabel;
  if (mb === 0) return unlimitedLabel;
  return mb >= 1024 ? `${(mb / 1024).toFixed(0)} GB` : `${mb} MB`;
}

export const AudioLimitSlider = memo(function AudioLimitSlider() {
  const t = useT();
  const audioLimit = useSlice('settings.core', (s) => s?.audio_cache_limit_mb ?? 1024);
  const cacheOff = audioLimit < 0;
  return (
    <SettingsRow
      title={t('stCacheAudioLimit')}
      desc={cacheOff ? t('stCacheAudioOffDesc') : t('stCacheAudioLimitDesc')}
      value={
        <SettingsChip tone={cacheOff ? 'bad' : undefined}>
          {formatLimit(audioLimit, t('stCacheOff'), t('stCacheUnlimited'))}
        </SettingsChip>
      }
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
          void rpc('settings.patch', { audio_cache_limit_mb: next })
            .then(() => {
              if (next < 0) {
                return rpc('cache.purge_played', { keep_urn: null });
              }
              if (next > 0) {
                return rpc('cache.enforce_limit', { limit_mb: next });
              }
            })
            .catch(() => {});
        }}
      />
      <div className="set-slider-ends">
        <span>{t('stCacheOff')}</span>
        <span>{t('stCacheUnlimited')}</span>
      </div>
    </SettingsRow>
  );
});

export const ImageLimitSlider = memo(function ImageLimitSlider() {
  const t = useT();
  const imageLimit = useSlice('settings.core', (s) => s?.image_cache_limit_mb ?? 1024);
  return (
    <SettingsRow
      title={t('stCacheImageLimit')}
      desc={t('stCacheImageLimitDesc')}
      value={
        <SettingsChip>
          {formatLimit(imageLimit, t('stCacheOff'), t('stCacheUnlimited'))}
        </SettingsChip>
      }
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
          void rpc('settings.patch', { image_cache_limit_mb: next })
            .then(() => rpc('image_cache.enforce_limit', { limit_mb: next }))
            .catch(() => {});
        }}
      />
      <div className="set-slider-ends">
        <span>256 MB</span>
        <span>{t('stCacheUnlimited')}</span>
      </div>
    </SettingsRow>
  );
});

export const VideoLimitSlider = memo(function VideoLimitSlider() {
  const t = useT();
  const videoLimit = useSlice('settings.core', (s) => s?.video_cache_limit_mb ?? 1024);
  return (
    <SettingsRow
      title={t('stCacheVideoLimit')}
      desc={t('stCacheVideoLimitDesc')}
      value={
        <SettingsChip>
          {formatLimit(videoLimit, t('stCacheOff'), t('stCacheUnlimited'))}
        </SettingsChip>
      }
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
          void rpc('settings.patch', { video_cache_limit_mb: next })
            .then(() => rpc('video.cache_enforce_limit', { limit_mb: next }))
            .catch(() => {});
        }}
      />
      <div className="set-slider-ends">
        <span>256 MB</span>
        <span>{t('stCacheUnlimited')}</span>
      </div>
    </SettingsRow>
  );
});
