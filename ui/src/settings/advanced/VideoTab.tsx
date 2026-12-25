import { memo, type ReactNode, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type { VideoKind, VideoPlace } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { ClapperboardIcon, FilmIcon, InfinityIcon, SparklesIcon, Switch } from '../../ui';
import { LayoutList, type LayoutListItem } from '../appearance/LayoutList';
import {
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import './AdvancedCards.css';

const DEFAULT_VIDEO_ORDER: VideoKind[] = ['clip', 'loop', 'generated'];
const EMPTY_VIDEO_OFF: VideoKind[] = [];

const KIND_META: Record<VideoKind, { label: MessageKey; icon: ReactNode; hint?: MessageKey }> = {
  clip: { label: 'stVideoClip', icon: <ClapperboardIcon size={15} /> },
  loop: { label: 'stVideoLoop', icon: <InfinityIcon size={15} /> },
  generated: {
    label: 'stVideoGenerated',
    icon: <SparklesIcon size={15} />,
    hint: 'stVideoGeneratedHint',
  },
};

export const VideoTab = memo(function VideoTab() {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.video_enabled ?? true);
  const appBg = useSlice('settings.core', (s) => s?.video_app_background ?? true);
  const place = useSlice('settings.core', (s) => s?.video_place ?? 'background');
  const opacity = useSlice('settings.core', (s) => s?.video_cover_opacity ?? 1);
  const order = useSlice('settings.core', (s) => s?.video_order ?? DEFAULT_VIDEO_ORDER);
  const off = useSlice('settings.core', (s) => s?.video_off ?? EMPTY_VIDEO_OFF);
  const h264 = useSlice('video.now', (v) => v?.h264 ?? true);

  useEffect(() => {
    const v = document.createElement('video');
    const canH264 = v.canPlayType('video/mp4; codecs="avc1.640028"') !== '';
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    void rpc('video.set_env', { h264: canH264, reduced_motion: reducedMotion }).catch(() => {});
  }, []);

  const live = enabled && h264;
  const coverActive = live && place === 'background';

  const move = (from: string, to: string) => {
    const fromIdx = order.indexOf(from as VideoKind);
    const toIdx = order.indexOf(to as VideoKind);
    if (fromIdx < 0 || toIdx < 0 || fromIdx === toIdx) return;
    const next = [...order];
    const [item] = next.splice(fromIdx, 1);
    if (item) next.splice(toIdx, 0, item);
    void rpc('settings.patch', { video_order: next }).catch(() => {});
  };

  const items: LayoutListItem[] = order.map((kind) => {
    const isOn = !off.includes(kind);
    const meta = KIND_META[kind];
    const label = t(meta.label);
    return {
      id: kind,
      icon: meta.icon,
      label: <span data-ui="settings-row">{label}</span>,
      hint: meta.hint ? t(meta.hint) : undefined,
      dimmed: !isOn,
      trailing: (
        <Switch
          checked={isOn}
          disabled={!live}
          label={label}
          onChange={(next) =>
            void rpc('settings.set_video_kind_on', { kind, on: next }).catch(() => {})
          }
        />
      ),
    };
  });

  return (
    <SettingsCard
      title={t('stVideoTitle')}
      icon={<FilmIcon size={17} />}
      action={
        h264 ? (
          <Switch
            checked={enabled}
            label={t('stVideoTitle')}
            onChange={(next) => void rpc('settings.patch', { video_enabled: next }).catch(() => {})}
          />
        ) : (
          <SettingsChip tone="warn">{t('stVideoNoCodec')}</SettingsChip>
        )
      }
    >
      <div className={live ? undefined : 'set-row-dim'} data-inert={!live ? 'true' : undefined}>
        <SettingsRow title={t('stVideoAppBg')} desc={t('stVideoAppBgDesc')}>
          <Switch
            checked={appBg}
            disabled={!live}
            label={t('stVideoAppBg')}
            onChange={(next) =>
              void rpc('settings.patch', { video_app_background: next }).catch(() => {})
            }
          />
        </SettingsRow>
        <SettingsRow title={t('stVideoPlace')}>
          <SettingsSegmented<VideoPlace>
            value={place}
            options={[
              { id: 'cover', label: t('stVideoCover'), disabled: !live },
              { id: 'background', label: t('stVideoBg'), disabled: !live },
            ]}
            onChange={(next) => void rpc('settings.patch', { video_place: next }).catch(() => {})}
          />
        </SettingsRow>
        <div
          className={coverActive ? 'set-row-wrap' : 'set-row-wrap set-row-dim'}
          data-inert={!coverActive ? 'true' : undefined}
        >
          <SettingsRow title={t('stVideoOpacity')}>
            <div className="set-video-opacity">
              <SettingsRange
                value={opacity}
                min={0}
                max={1}
                step={0.05}
                disabled={!coverActive}
                ariaLabel={t('stVideoOpacity')}
                onChange={(v) =>
                  void rpc('settings.patch', { video_cover_opacity: v }).catch(() => {})
                }
              />
              <span className="set-chip set-video-opacity__val">{Math.round(opacity * 100)}%</span>
            </div>
          </SettingsRow>
        </div>
        <div data-ui="settings-row" className="set-row set-video-order">
          <p className="set-video-order__title">{t('stVideoOrder')}</p>
          <LayoutList items={items} onMove={move} />
        </div>
      </div>
    </SettingsCard>
  );
});
