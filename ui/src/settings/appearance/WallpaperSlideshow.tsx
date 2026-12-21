import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { WallpaperRotationOrder } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { NextIcon, Switch } from '../../ui';
import { SettingsButton, SettingsRow, SettingsSegmented } from '../primitives';

const EMPTY_NAMES: string[] = [];
const EMPTY_INTERVALS: number[] = [];

export const WallpaperSlideshow = memo(function WallpaperSlideshow() {
  const t = useT();
  const enabled = useSlice('wallpaper.state', (s) => s?.rotation ?? false);
  const names = useSlice('wallpaper.state', (s) => s?.rotation_names ?? EMPTY_NAMES);
  const defaultMinutes = useSlice('ui.appearance_meta', (m) => m?.default_rotation_minutes);
  const minutes = useSlice('wallpaper.state', (s) => s?.rotation_minutes) ?? defaultMinutes;
  const order = useSlice('wallpaper.state', (s) => s?.rotation_order ?? 'sequence');
  const intervals = useSlice('ui.appearance_meta', (m) => m?.rotation_minutes ?? EMPTY_INTERVALS);

  const ready = names.length >= 2;

  const intervalOptions = intervals.map((m) => ({
    id: String(m),
    label:
      m < 60
        ? t('apWpIntervalMin', { count: m })
        : t('apWpIntervalHour', { count: Math.round(m / 60) }),
  }));

  const orderOptions: Array<{ id: WallpaperRotationOrder; label: string }> = [
    { id: 'sequence', label: t('apWpOrderSequence') },
    { id: 'shuffle', label: t('apWpOrderShuffle') },
  ];

  return (
    <>
      <SettingsRow title={t('stSlideshow')} desc={t('apWpSlideshowDesc')}>
        <Switch
          checked={enabled}
          label={t('stSlideshow')}
          onChange={(v) => void rpc('wallpaper.set_rotation', { enabled: v }).catch(() => {})}
        />
      </SettingsRow>

      {enabled && (
        <>
          <div className="set-row ap-row-between" style={{ padding: '10px 0' }}>
            <span className={ready ? 'set-muted' : 'ap-warn-text'} style={{ flex: 1 }}>
              {ready
                ? t('apWpSlideshowSelected', { count: names.length })
                : t('apWpSlideshowNeedTwo')}
            </span>
            <SettingsButton
              disabled={!ready}
              icon={<NextIcon size={12} />}
              label={t('apWpSlideshowNext')}
              onClick={() => void rpc('wallpaper.next').catch(() => {})}
            />
          </div>

          <SettingsRow title={t('apWpSlideshowInterval')}>
            <SettingsSegmented
              value={String(minutes)}
              options={intervalOptions}
              onChange={(v) =>
                void rpc('settings.desktop_patch', {
                  wallpaper_rotation_minutes: Number(v),
                }).catch(() => {})
              }
            />
          </SettingsRow>

          <SettingsRow title={t('apWpSlideshowOrder')}>
            <SettingsSegmented
              value={order}
              options={orderOptions}
              onChange={(v) =>
                void rpc('settings.desktop_patch', {
                  wallpaper_rotation_order: v,
                }).catch(() => {})
              }
            />
          </SettingsRow>
        </>
      )}
    </>
  );
});
