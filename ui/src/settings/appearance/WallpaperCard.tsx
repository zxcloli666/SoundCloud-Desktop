import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { WallpaperItem, WallpaperRotationOrder } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CloseIcon, ImageIcon, Switch } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';
import { WallpaperSearchBox } from './WallpaperSearchBox';

const EMPTY_WALLS: WallpaperItem[] = [];
const EMPTY_NAMES: string[] = [];
const ROTATION_MINS = [1, 5, 15, 30, 60] as const;

export const WallpaperCard = memo(function WallpaperCard() {
  const t = useT();
  const list = useSlice('wallpaper.list', (l) => l ?? EMPTY_WALLS);
  const current = useSlice('wallpaper.state', (w) => w?.name ?? '');
  const following = useSlice('wallpaper.state', (w) => w?.followingDesktop ?? false);
  const desktopAvail = useSlice('wallpaper.state', (w) => w?.desktopAvailable ?? false);
  const opacity = useSlice('settings.desktop', (s) => s?.backgroundOpacity ?? 0.15);
  const dim = useSlice('settings.desktop', (s) => s?.backgroundDim ?? 0);
  const blur = useSlice('settings.desktop', (s) => s?.backgroundBlur ?? 0);
  const liveBg = useSlice('settings.desktop', (s) => s?.liveBackground ?? true);
  const deckOpacity = useSlice('settings.desktop', (s) => s?.deckCoverOpacity ?? 1);
  const rotation = useSlice('settings.desktop', (s) => s?.wallpaperRotation ?? false);
  const rotMins = useSlice('settings.desktop', (s) => s?.wallpaperRotationMinutes ?? 15);
  const rotOrder = useSlice('settings.desktop', (s) => s?.wallpaperRotationOrder ?? 'sequence');
  const rotNames = useSlice('settings.desktop', (s) => s?.wallpaperRotationNames ?? EMPTY_NAMES);

  const [urlOpen, setUrlOpen] = useState(false);
  const [urlValue, setUrlValue] = useState('');
  const [searchOpen, setSearchOpen] = useState(false);

  return (
    <SettingsCard title={t('stWallpaperTitle')} icon={<ImageIcon size={17} />}>
      <SettingsBlock>
        <div className="set-thumbs">
          <button
            type="button"
            className="set-thumb"
            aria-pressed={!current && !following}
            onClick={() => void rpc('wallpaper.clear').catch(() => {})}
          >
            <span>{t('stWallpaperNone')}</span>
          </button>

          {desktopAvail && (
            <button
              type="button"
              className="set-thumb"
              aria-pressed={following}
              onClick={() =>
                void rpc('wallpaper.follow_desktop', { enabled: !following }).catch(() => {})
              }
            >
              <span>{t('stWallpaperDesktop')}</span>
            </button>
          )}

          {list.map((item) => {
            const active = current === item.name;
            const inRot = rotNames.includes(item.name);
            return (
              <div key={item.name} style={{ position: 'relative' }}>
                <button
                  type="button"
                  className="set-thumb"
                  aria-pressed={active}
                  onClick={() => void rpc('wallpaper.select', { name: item.name }).catch(() => {})}
                >
                  <img src={item.url} alt="" loading="lazy" />
                </button>
                <button
                  type="button"
                  aria-label="Delete"
                  style={{
                    position: 'absolute',
                    top: 4,
                    right: 4,
                    width: 20,
                    height: 20,
                    border: 0,
                    borderRadius: 999,
                    background: 'rgb(0 0 0 / 0.65)',
                    color: '#fff',
                    cursor: 'pointer',
                    display: 'grid',
                    placeItems: 'center',
                  }}
                  onClick={() => void rpc('wallpaper.delete', { name: item.name }).catch(() => {})}
                >
                  <CloseIcon size={10} />
                </button>
                {rotation && (
                  <button
                    type="button"
                    className="sound-mini-btn"
                    data-active={inRot ? 'true' : 'false'}
                    style={{ position: 'absolute', bottom: 4, left: 4 }}
                    onClick={() =>
                      void rpc('wallpaper.toggle_rotation_item', { name: item.name }).catch(
                        () => {},
                      )
                    }
                  >
                    {inRot ? '✓' : '+'}
                  </button>
                )}
              </div>
            );
          })}

          <button
            type="button"
            className="set-thumb"
            data-dashed=""
            onClick={() => void rpc('wallpaper.pick', {}).catch(() => {})}
          >
            <span>{t('stWallpaperAddFile')}</span>
          </button>

          <button
            type="button"
            className="set-thumb"
            data-dashed=""
            onClick={() => setUrlOpen((v) => !v)}
          >
            <span>URL</span>
          </button>

          <button
            type="button"
            className="set-thumb"
            data-dashed=""
            onClick={() => setSearchOpen((v) => !v)}
          >
            <span>{t('stWallpaperSearch')}</span>
          </button>
        </div>

        {urlOpen && (
          <div className="set-inline-row" style={{ marginTop: 10 }}>
            <input
              type="url"
              value={urlValue}
              placeholder="https://..."
              className="set-input"
              style={{ flex: 1 }}
              onChange={(e) => setUrlValue(e.target.value)}
            />
            <SettingsButton
              tone="accent"
              label="Download"
              onClick={() => {
                if (!urlValue.trim()) return;
                void rpc('wallpaper.download', { url: urlValue.trim() }).catch(() => {});
                setUrlValue('');
                setUrlOpen(false);
              }}
            />
          </div>
        )}
      </SettingsBlock>

      {searchOpen && <WallpaperSearchBox />}

      {(rotation || list.length > 1) && (
        <>
          <SettingsRow title={t('stSlideshow')}>
            <div className="set-inline-row">
              {rotation && (
                <SettingsButton
                  tone="quiet"
                  label="Next"
                  onClick={() => void rpc('wallpaper.next').catch(() => {})}
                />
              )}
              <Switch
                checked={rotation}
                label={t('stSlideshow')}
                onChange={(next) =>
                  void rpc('wallpaper.set_rotation', { enabled: next }).catch(() => {})
                }
              />
            </div>
          </SettingsRow>
          {rotation && (
            <SettingsRow title="Interval & Order">
              <div className="set-inline-row">
                <SettingsSegmented
                  value={String(rotMins)}
                  options={ROTATION_MINS.map((m) => ({ id: String(m), label: `${m}m` }))}
                  onChange={(v) =>
                    void rpc('settings.desktop_patch', {
                      wallpaperRotationMinutes: Number(v),
                    }).catch(() => {})
                  }
                />
                <SettingsSegmented<WallpaperRotationOrder>
                  value={rotOrder}
                  options={[
                    { id: 'sequence', label: '1→N' },
                    { id: 'shuffle', label: 'Shuffle' },
                  ]}
                  onChange={(next) =>
                    void rpc('settings.desktop_patch', { wallpaperRotationOrder: next }).catch(
                      () => {},
                    )
                  }
                />
              </div>
            </SettingsRow>
          )}
        </>
      )}

      {(current || following) && (
        <>
          <SettingsRow title={t('stWallpaperDim')} value={`${Math.round(dim * 100)}%`} stacked>
            <SettingsRange
              value={dim}
              min={0}
              max={0.85}
              step={0.05}
              ariaLabel={t('stWallpaperDim')}
              onChange={(v) =>
                void rpc('settings.desktop_patch', { backgroundDim: v }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow
            title={t('stWallpaperOpacity')}
            value={`${Math.round(opacity * 100)}%`}
            stacked
          >
            <SettingsRange
              value={opacity}
              min={0}
              max={0.7}
              step={0.05}
              ariaLabel={t('stWallpaperOpacity')}
              onChange={(v) =>
                void rpc('settings.desktop_patch', { backgroundOpacity: v }).catch(() => {})
              }
            />
          </SettingsRow>
          <SettingsRow title={t('stWallpaperBlur')} value={`${Math.round(blur)} px`} stacked>
            <SettingsRange
              value={blur}
              min={0}
              max={40}
              step={1}
              ariaLabel={t('stWallpaperBlur')}
              onChange={(v) =>
                void rpc('settings.desktop_patch', { backgroundBlur: v }).catch(() => {})
              }
            />
          </SettingsRow>
        </>
      )}

      <SettingsRow title={t('stWallpaperLive')} desc={t('stWallpaperLiveDesc')}>
        <Switch
          checked={liveBg}
          label={t('stWallpaperLive')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { liveBackground: next }).catch(() => {})
          }
        />
      </SettingsRow>

      <SettingsRow
        title={t('stDeckCoverOpacity')}
        value={`${Math.round(deckOpacity * 100)}%`}
        stacked
      >
        <SettingsRange
          value={deckOpacity}
          min={0}
          max={1}
          step={0.05}
          ariaLabel={t('stDeckCoverOpacity')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { deckCoverOpacity: v }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});
