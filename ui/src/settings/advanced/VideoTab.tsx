import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { VideoKind, VideoPlace } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { FilmIcon, Switch } from '../../ui';
import { SettingsCard, SettingsRange, SettingsRow, SettingsSegmented } from '../primitives';

const DEFAULT_VIDEO_ORDER: VideoKind[] = ['clip', 'loop', 'generated'];
const EMPTY_VIDEO_OFF: VideoKind[] = [];

export const VideoTab = memo(function VideoTab() {
  const t = useT();
  const enabled = useSlice('settings.core', (s) => s?.videoEnabled ?? true);
  const place = useSlice('settings.core', (s) => s?.videoPlace ?? 'background');
  const opacity = useSlice('settings.core', (s) => s?.videoCoverOpacity ?? 1);
  const order = useSlice('settings.core', (s) => s?.videoOrder ?? DEFAULT_VIDEO_ORDER);
  const off = useSlice('settings.core', (s) => s?.videoOff ?? EMPTY_VIDEO_OFF);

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
        <Switch
          checked={enabled}
          label={t('stVideoTitle')}
          onChange={(next) => void rpc('settings.patch', { videoEnabled: next }).catch(() => {})}
        />
      }
    >
      <SettingsRow title={t('stVideoPlace')}>
        <SettingsSegmented<VideoPlace>
          value={place}
          options={[
            { id: 'cover', label: t('stVideoCover') },
            { id: 'background', label: t('stVideoBg') },
          ]}
          onChange={(next) => void rpc('settings.patch', { videoPlace: next }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stVideoOpacity')} value={`${Math.round(opacity * 100)}%`} stacked>
        <SettingsRange
          value={opacity}
          min={0}
          max={1}
          step={0.05}
          ariaLabel={t('stVideoOpacity')}
          onChange={(v) => void rpc('settings.patch', { videoCoverOpacity: v }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stVideoOrder')} stacked>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          {order.map((kind, idx) => {
            const isOn = !off.includes(kind);
            return (
              <div
                key={kind}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '6px 10px',
                  borderRadius: 10,
                  background: 'var(--set-well)',
                  fontSize: 12.5,
                }}
              >
                <span>{kind}</span>
                <div className="set-inline-row" style={{ gap: 6 }}>
                  <button
                    type="button"
                    className="sound-mini-btn"
                    disabled={idx === 0}
                    onClick={() => move(idx, -1)}
                  >
                    ↑
                  </button>
                  <button
                    type="button"
                    className="sound-mini-btn"
                    disabled={idx === order.length - 1}
                    onClick={() => move(idx, 1)}
                  >
                    ↓
                  </button>
                  <Switch
                    checked={isOn}
                    label={kind}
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
    </SettingsCard>
  );
});
