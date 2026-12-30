import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { PlayerSeekStyle } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ExpandIcon,
  imageProxyUrl,
  PaletteIcon,
  RotateCcwIcon,
  SafeImg,
  SlidersIcon,
  Switch,
} from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow, SettingsSegmented } from '../primitives';

export { AppIconCard } from './AppIconCard';
export { FontCard } from './FontCard';
export { MiniPlayerCard } from './MiniPlayerCard';
export { PerformanceCard } from './PerformanceCard';

const EMPTY_SCALES: number[] = [];

export const UiScaleCard = memo(function UiScaleCard() {
  const t = useT();
  const scales = useSlice('ui.appearance_meta', (m) => m?.ui_scales ?? EMPTY_SCALES);
  const defaultScale = useSlice('ui.appearance_meta', (m) => m?.ui_scale_default);
  const scale = useSlice('settings.desktop', (s) => s?.ui_scale) ?? defaultScale;
  const isMacos = useSlice('ui.appearance_meta', (m) => m?.is_macos ?? false);
  const mod = isMacos ? '⌘' : 'Ctrl';

  if (scales.length === 0 || defaultScale === undefined || scale === undefined) return null;

  return (
    <SettingsCard
      title={t('stUiScale')}
      desc={t('stUiScaleDesc')}
      icon={<ExpandIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          disabled={scale === defaultScale}
          icon={<RotateCcwIcon size={13} />}
          label={t('apUiScaleReset')}
          onClick={() =>
            void rpc('settings.desktop_patch', { ui_scale: defaultScale }).catch(() => {})
          }
        />
      }
    >
      <div
        className="ap-scale-grid"
        style={{ gridTemplateColumns: `repeat(${scales.length}, minmax(0, 1fr))` }}
      >
        {scales.map((value) => (
          <button
            key={value}
            type="button"
            data-active={scale === value ? 'true' : 'false'}
            aria-pressed={scale === value}
            title={value === defaultScale ? t('apUiScaleDefault') : undefined}
            onClick={() => void rpc('settings.desktop_patch', { ui_scale: value }).catch(() => {})}
            className="set-tile"
          >
            <span className="set-tile-art ap-scale-art">
              <span style={{ fontSize: `${Math.round(16 * (value / defaultScale))}px` }}>Aa</span>
            </span>
            <span className="set-tile-label ap-scale-label">
              {value}%{value === defaultScale && <span className="ap-scale-dot" />}
            </span>
          </button>
        ))}
      </div>
      <div className="set-row ap-scale-keys">
        <span className="ap-scale-key-item">
          <kbd className="set-kbd">{mod}</kbd>
          <kbd className="set-kbd">+</kbd>
          <kbd className="set-kbd">{mod}</kbd>
          <kbd className="set-kbd">−</kbd>
          <span>{t('apUiScaleKeysStep')}</span>
        </span>
        <span className="ap-scale-key-item">
          <kbd className="set-kbd">{mod}</kbd>
          <kbd className="set-kbd">0</kbd>
          <span>{t('apUiScaleKeysReset')}</span>
        </span>
        <span className="ap-scale-key-item">
          <kbd className="set-kbd">{mod}</kbd>
          <kbd className="set-kbd">{t('apUiScaleWheel')}</kbd>
          <span>{t('apUiScaleKeysWheel')}</span>
        </span>
      </div>
    </SettingsCard>
  );
});

function rgbCss(c: readonly [number, number, number], alpha = 1): string {
  return `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${alpha})`;
}

const CoverPreview = memo(function CoverPreview() {
  const t = useT();
  const coverRaw = useSlice('ui.player_track', (tr) => tr?.cover_raw ?? null);
  const cover = useSlice('palette.current', (p) => p?.cover ?? null);
  const artwork = imageProxyUrl(coverRaw, 't200x200');
  const a = cover?.tint_primary ?? null;
  const b = cover?.tint_secondary ?? null;

  if (!artwork || !cover || !a || !b) {
    return (
      <div
        className="ap-cover-preview ap-cover-preview--idle"
        style={{ background: 'rgb(var(--ink) / 0.02)' }}
      >
        {t('apCoverPreviewIdle')}
      </div>
    );
  }

  return (
    <div
      className="ap-cover-preview"
      style={{
        background: `radial-gradient(80% 120% at 0% 0%, ${rgbCss(a, 0.55)}, transparent 70%), radial-gradient(70% 110% at 100% 100%, ${rgbCss(b, 0.4)}, transparent 70%), rgb(var(--ink) / 0.02)`,
      }}
    >
      <SafeImg src={artwork} alt="" className="ap-cover-art" decoding="async" />
      <div className="ap-cover-swatches">
        <span className="ap-cover-swatch" style={{ backgroundColor: rgbCss(a) }} />
        <span className="ap-cover-swatch" style={{ backgroundColor: rgbCss(b) }} />
        {cover.accent && (
          <span className="ap-cover-swatch" style={{ backgroundColor: cover.accent }} />
        )}
      </div>
    </div>
  );
});

export const CoverColorsCard = memo(function CoverColorsCard() {
  const t = useT();
  const coverTint = useSlice('settings.desktop', (s) => s?.cover_tint ?? false);
  const coverAccent = useSlice('settings.desktop', (s) => s?.cover_accent ?? false);

  return (
    <SettingsCard
      title={t('stCoverTitle')}
      desc={t('stCoverDesc')}
      icon={<PaletteIcon size={17} />}
    >
      <CoverPreview />
      <SettingsRow title={t('stCoverTint')} desc={t('stCoverTintDesc')}>
        <Switch
          checked={coverTint}
          label={t('stCoverTint')}
          onChange={(v) => void rpc('settings.desktop_patch', { cover_tint: v }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stCoverAccent')} desc={t('stCoverAccentDesc')}>
        <Switch
          checked={coverAccent}
          label={t('stCoverAccent')}
          onChange={(v) => void rpc('settings.desktop_patch', { cover_accent: v }).catch(() => {})}
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const PlayerSeekStyleCard = memo(function PlayerSeekStyleCard() {
  const t = useT();
  const seekStyle = useSlice('settings.desktop', (s) => s?.player_seek_style ?? 'waveform');
  const showStars = useSlice('settings.desktop', (s) => s?.show_stars_background ?? true);
  const hideSides = useSlice('settings.desktop', (s) => s?.hide_flowdeck_sides ?? false);
  const queuePinned = useSlice('settings.desktop', (s) => s?.queue_panel_pinned ?? false);
  const searchTileLabels = useSlice(
    'settings.desktop',
    (s) => s?.search_tiles_always_show_labels ?? true,
  );

  return (
    <SettingsCard
      title={t('stPlayerSeekStyle')}
      desc={t('stPlayerSeekStyleDesc')}
      icon={<SlidersIcon size={17} />}
      action={
        <SettingsSegmented<PlayerSeekStyle>
          value={seekStyle}
          options={[
            { id: 'waveform', label: t('stPlayerSeekWaveform') },
            { id: 'bar', label: t('stPlayerSeekBar') },
          ]}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { player_seek_style: next }).catch(() => {})
          }
        />
      }
    >
      <SettingsRow title={t('stStarsBg')} desc={t('stStarsBgDesc')}>
        <Switch
          checked={showStars}
          label={t('stStarsBg')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { show_stars_background: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stHideFlowdeckSides')} desc={t('stHideFlowdeckSidesDesc')}>
        <Switch
          checked={hideSides}
          label={t('stHideFlowdeckSides')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { hide_flowdeck_sides: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stQueuePanelPinned')} desc={t('stQueuePanelPinnedDesc')}>
        <Switch
          checked={queuePinned}
          label={t('stQueuePanelPinned')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { queue_panel_pinned: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stSearchTilesLabels')} desc={t('stSearchTilesLabelsDesc')}>
        <Switch
          checked={searchTileLabels}
          label={t('stSearchTilesLabels')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { search_tiles_always_show_labels: v }).catch(
              () => {},
            )
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});
