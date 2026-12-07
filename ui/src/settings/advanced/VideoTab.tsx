import { memo, type ReactNode, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type { VideoKind, VideoPlace } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { FilmIcon, RepeatIcon, SparklesIcon, Switch } from '../../ui';
import {
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const DEFAULT_VIDEO_ORDER: VideoKind[] = ['clip', 'loop', 'generated'];
const EMPTY_VIDEO_OFF: VideoKind[] = [];

const KIND_META: Record<VideoKind, { label: MessageKey; icon: ReactNode; hint?: MessageKey }> = {
  clip: { label: 'stVideoClip', icon: <FilmIcon size={15} /> },
  loop: { label: 'stVideoLoop', icon: <RepeatIcon size={15} /> },
  generated: {
    label: 'stVideoGenerated',
    icon: <SparklesIcon size={15} />,
    hint: 'stVideoGeneratedHint',
  },
};

export const VideoTab = memo(function VideoTab() {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.videoEnabled ?? true);
  const place = useSlice('settings.core', (s) => s?.videoPlace ?? 'background');
  const opacity = useSlice('settings.core', (s) => s?.videoCoverOpacity ?? 1);
  const order = useSlice('settings.core', (s) => s?.videoOrder ?? DEFAULT_VIDEO_ORDER);
  const off = useSlice('settings.core', (s) => s?.videoOff ?? EMPTY_VIDEO_OFF);
  const h264 = useSlice('video.now', (v) => v?.h264 ?? true);

  useEffect(() => {
    const v = document.createElement('video');
    const canH264 = v.canPlayType('video/mp4; codecs="avc1.640028"') !== '';
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    void rpc('video.set_env', { h264: canH264, reducedMotion }).catch(() => {});
  }, []);

  const live = enabled && h264;
  const coverActive = live && place === 'background';

  const move = (idx: number, dir: -1 | 1) => {
    const target = idx + dir;
    if (target < 0 || target >= order.length) return;
    const next = [...order];
    const [item] = next.splice(idx, 1);
    if (item) next.splice(target, 0, item);
    void rpc('settings.patch', { videoOrder: next }).catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stVideoTitle')}
      icon={<FilmIcon size={17} />}
      action={
        h264 ? (
          <Switch
            checked={enabled}
            label={t('stVideoTitle')}
            onChange={(next) => void rpc('settings.patch', { videoEnabled: next }).catch(() => {})}
          />
        ) : (
          <SettingsChip tone="warn">{t('stVideoNoCodec')}</SettingsChip>
        )
      }
    >
      <div className={live ? undefined : 'set-row-dim'} data-inert={!live ? 'true' : undefined}>
        <SettingsRow title={t('stVideoPlace')}>
          <SettingsSegmented<VideoPlace>
            value={place}
            options={[
              { id: 'cover', label: t('stVideoCover'), disabled: !live },
              { id: 'background', label: t('stVideoBg'), disabled: !live },
            ]}
            onChange={(next) => void rpc('settings.patch', { videoPlace: next }).catch(() => {})}
          />
        </SettingsRow>
        <div
          className={coverActive ? undefined : 'set-row-dim'}
          data-inert={!coverActive ? 'true' : undefined}
        >
          <SettingsRow
            title={t('stVideoOpacity')}
            value={<SettingsChip>{Math.round(opacity * 100)}%</SettingsChip>}
            stacked
          >
            <SettingsRange
              value={opacity}
              min={0}
              max={1}
              step={0.05}
              disabled={!coverActive}
              ariaLabel={t('stVideoOpacity')}
              onChange={(v) => void rpc('settings.patch', { videoCoverOpacity: v }).catch(() => {})}
            />
          </SettingsRow>
        </div>
        <SettingsRow title={t('stVideoOrder')} stacked>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {order.map((kind, idx) => {
              const isOn = !off.includes(kind);
              const meta = KIND_META[kind];
              const label = t(meta.label);
              return (
                <div
                  key={kind}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    gap: 10,
                    padding: '8px 10px',
                    borderRadius: 10,
                    background: 'var(--set-well)',
                    fontSize: 13,
                    opacity: isOn ? 1 : 0.52,
                  }}
                >
                  <div className="set-inline-row" style={{ gap: 10, minWidth: 0, flex: 1 }}>
                    <span
                      className="set-hk-row__icon"
                      style={
                        isOn
                          ? {
                              color: 'var(--color-accent)',
                              background:
                                'color-mix(in srgb, var(--color-accent) 14%, transparent)',
                            }
                          : undefined
                      }
                    >
                      {meta.icon}
                    </span>
                    <div style={{ minWidth: 0 }}>
                      <div data-ui="settings-row">{label}</div>
                      {meta.hint && <div className="set-muted">{t(meta.hint)}</div>}
                    </div>
                  </div>
                  <div className="set-inline-row" style={{ gap: 6 }}>
                    <button
                      type="button"
                      className="sound-mini-btn"
                      aria-label={t('stVideoMoveUp')}
                      disabled={!live || idx === 0}
                      onClick={() => move(idx, -1)}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      className="sound-mini-btn"
                      aria-label={t('stVideoMoveDown')}
                      disabled={!live || idx === order.length - 1}
                      onClick={() => move(idx, 1)}
                    >
                      ↓
                    </button>
                    <Switch
                      checked={isOn}
                      disabled={!live}
                      label={label}
                      onChange={(next) =>
                        void rpc('settings.set_video_kind_on', { kind, on: next }).catch(() => {})
                      }
                    />
                  </div>
                </div>
              );
            })}
          </div>
        </SettingsRow>
      </div>
    </SettingsCard>
  );
});
