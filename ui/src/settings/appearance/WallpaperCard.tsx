import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { WallpaperItem } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import {
  CheckIcon,
  ImageIcon,
  ImagePlusIcon,
  LinkIcon,
  LoaderIcon,
  SearchIcon,
  Switch,
} from '../../ui';
import { SettingsBlock, SettingsButton, SettingsCard, SettingsRow } from '../primitives';
import { WallpaperSearchBox } from './WallpaperSearchBox';
import { WallpaperSlideshow } from './WallpaperSlideshow';
import { AddThumb, DesktopThumb, WallSlider, WallThumb } from './WallpaperTiles';

const EMPTY_LIST: WallpaperItem[] = [];
const EMPTY_NAMES: string[] = [];

export const WallpaperCard = memo(function WallpaperCard() {
  const t = useT();
  const state = useSlice('wallpaper.state', (v) => v);
  const list = useSlice('wallpaper.list', (v) => v ?? EMPTY_LIST);
  const meta = useSlice('ui.appearance_meta', (v) => v);
  const searchOpen = useSlice('ui.appearance_wallpaper_search', (s) => s?.open ?? false);
  const liveBg = useSlice('settings.desktop', (s) => s?.live_background ?? true);
  const deckCoverOpacity = useSlice('settings.desktop', (s) => s?.deck_cover_opacity);
  const downloadingUrl = useSlice(
    'ui.appearance_actions',
    (a) => a?.wallpaper_downloading_url ?? false,
  );
  const pickingFile = useSlice('ui.appearance_actions', (a) => a?.wallpaper_picking_file ?? false);

  const [showUrl, setShowUrl] = useState(false);
  const [urlDraft, setUrlDraft] = useState('');

  const activeName = state?.name ?? null;
  const activeUrl = state?.url ?? null;
  const followingDesktop = state?.following_desktop ?? false;
  const desktopAvailable = state?.desktop_available ?? false;
  const desktopProbing = state?.desktop_probing ?? false;
  const desktopLost = state?.desktop_lost ?? false;
  const rotation = state?.rotation ?? false;
  const rotationNames = state?.rotation_names ?? EMPTY_NAMES;
  const rotationOrder = state?.rotation_order ?? 'sequence';
  const dimRange = meta?.wallpaper_dim;
  const opacityRange = meta?.wallpaper_opacity;
  const blurRange = meta?.wallpaper_blur;
  const deckRange = meta?.deck_cover_opacity;
  const dim = dimRange ? (state?.dim ?? dimRange.default) : null;
  const opacity = opacityRange ? (state?.opacity ?? opacityRange.default) : null;
  const blur = blurRange ? (state?.blur ?? blurRange.default) : null;
  const deckCover = deckRange ? (deckCoverOpacity ?? deckRange.default) : null;

  const downloadUrl = () => {
    const trimmed = urlDraft.trim();
    if (!trimmed || downloadingUrl) return;
    void rpc('ui.appearance_wallpaper_download', { url: trimmed })
      .then((ok) => {
        if (ok) {
          setUrlDraft('');
          setShowUrl(false);
        }
      })
      .catch(() => {});
  };

  const pickFile = () => {
    if (pickingFile) return;
    void rpc('ui.appearance_wallpaper_pick', {
      dialog: { title: t('stWallpaperAddFile'), label: t('stWallpaperTitle') },
    }).catch(() => {});
  };

  return (
    <SettingsCard title={t('stWallpaperTitle')} icon={<ImageIcon size={17} />}>
      <SettingsBlock>
        <div className="set-thumbs">
          <button
            type="button"
            className="set-thumb"
            aria-pressed={!activeName}
            onClick={() => void rpc('wallpaper.clear').catch(() => {})}
          >
            {t('stWallpaperNone')}
          </button>

          <DesktopThumb
            following={followingDesktop}
            available={desktopAvailable}
            probing={desktopProbing}
            lost={desktopLost}
            url={activeUrl}
            onClick={() =>
              void rpc('wallpaper.follow_desktop', { enabled: !followingDesktop }).catch(() => {})
            }
          />

          {list.map((item) => {
            const slot = rotation ? rotationNames.indexOf(item.name) : -1;
            const picked = activeName === item.name;
            const badge =
              slot >= 0 ? (
                rotationOrder === 'sequence' ? (
                  slot + 1
                ) : (
                  <CheckIcon size={11} />
                )
              ) : picked ? (
                <CheckIcon size={11} />
              ) : null;
            return (
              <WallThumb
                key={item.name}
                url={item.url}
                pressed={rotation ? slot >= 0 : picked}
                dim={rotation && slot < 0}
                badge={badge}
                onClick={() => {
                  if (rotation) {
                    void rpc('wallpaper.toggle_rotation_item', { name: item.name }).catch(() => {});
                  } else if (picked) {
                    void rpc('wallpaper.clear').catch(() => {});
                  } else {
                    void rpc('wallpaper.select', { name: item.name }).catch(() => {});
                  }
                }}
                onRemove={() => void rpc('wallpaper.delete', { name: item.name }).catch(() => {})}
              />
            );
          })}

          <AddThumb
            icon={
              pickingFile ? (
                <LoaderIcon size={15} className="ap-spin" />
              ) : (
                <ImagePlusIcon size={15} />
              )
            }
            label={t('stWallpaperAddFile')}
            disabled={pickingFile}
            onClick={pickFile}
          />
          <AddThumb
            icon={<LinkIcon size={15} />}
            label={t('apWpUrl')}
            pressed={showUrl}
            onClick={() => {
              setShowUrl((v) => !v);
              if (searchOpen) {
                void rpc('ui.appearance_wallpaper_search_action', {
                  kind: 'set_open',
                  open: false,
                }).catch(() => {});
              }
            }}
          />
          <AddThumb
            icon={<SearchIcon size={15} />}
            label={t('stWallpaperSearch')}
            pressed={searchOpen}
            onClick={() => {
              setShowUrl(false);
              void rpc('ui.appearance_wallpaper_search_action', {
                kind: 'set_open',
                open: !searchOpen,
              }).catch(() => {});
            }}
          />
        </div>

        {followingDesktop && desktopLost && (
          <div className="ap-banner ap-banner--warn" style={{ marginTop: 10 }}>
            <span className="ap-banner__text">{t('apWpDesktopLost')}</span>
          </div>
        )}

        {showUrl && (
          <div className="set-inline-row" style={{ marginTop: 12 }}>
            <input
              type="text"
              value={urlDraft}
              onChange={(e) => setUrlDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') downloadUrl();
              }}
              placeholder={t('apBgUrlPlaceholder')}
              className="set-input"
              style={{ flex: 1, minWidth: 180 }}
            />
            <SettingsButton
              tone="accent"
              disabled={downloadingUrl || !urlDraft.trim()}
              icon={downloadingUrl ? <LoaderIcon size={13} className="ap-spin" /> : undefined}
              label={downloadingUrl ? undefined : t('apDownload')}
              onClick={downloadUrl}
            />
          </div>
        )}

        {searchOpen && (
          <ProfileScope id="appearance-wallpaper-search">
            <WallpaperSearchBox />
          </ProfileScope>
        )}
      </SettingsBlock>

      {(rotation || list.length > 1) && <WallpaperSlideshow />}

      {activeName &&
        dimRange &&
        opacityRange &&
        blurRange &&
        dim !== null &&
        opacity !== null &&
        blur !== null && (
          <>
            <WallSlider
              title={t('stWallpaperDim')}
              value={dim}
              range={dimRange}
              label={`${Math.round(dim * 100)}%`}
              onChange={(v) =>
                void rpc('settings.desktop_patch', {
                  background_dim: Math.round(v * 100) / 100,
                }).catch(() => {})
              }
            />
            <WallSlider
              title={t('stWallpaperOpacity')}
              value={opacity}
              range={opacityRange}
              label={`${Math.round(opacity * 100)}%`}
              onChange={(v) =>
                void rpc('settings.desktop_patch', {
                  background_opacity: Math.round(v * 100) / 100,
                }).catch(() => {})
              }
            />
            <WallSlider
              title={t('stWallpaperBlur')}
              value={blur}
              range={blurRange}
              label={`${blur}px`}
              onChange={(v) =>
                void rpc('settings.desktop_patch', { background_blur: Math.round(v) }).catch(
                  () => {},
                )
              }
            />
          </>
        )}

      <SettingsRow title={t('stWallpaperLive')} desc={t('stWallpaperLiveDesc')}>
        <Switch
          checked={liveBg}
          label={t('stWallpaperLive')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { live_background: v }).catch(() => {})
          }
        />
      </SettingsRow>

      {deckRange && deckCover !== null && (
        <WallSlider
          title={t('stDeckCoverOpacity')}
          value={deckCover}
          range={deckRange}
          label={`${Math.round(deckCover * 100)}%`}
          onChange={(v) =>
            void rpc('settings.desktop_patch', {
              deck_cover_opacity: Math.round(v * 100) / 100,
            }).catch(() => {})
          }
        />
      )}
    </SettingsCard>
  );
});
