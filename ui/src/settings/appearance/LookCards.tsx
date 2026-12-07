import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import {
  ExpandIcon,
  imageProxyUrl,
  MiniPlayerIcon,
  PaletteIcon,
  RotateCcwIcon,
  Switch,
} from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
} from '../primitives';

export { AppIconCard } from './AppIconCard';
export { FontCard } from './FontCard';
export { PerformanceCard } from './PerformanceCard';

const EMPTY_SCALES: number[] = [];

export const UiScaleCard = memo(function UiScaleCard() {
  const t = useT();
  const scales = useSlice('ui.appearance_meta', (m) => m?.uiScales ?? EMPTY_SCALES);
  const defaultScale = useSlice('ui.appearance_meta', (m) => m?.uiScaleDefault);
  const scale = useSlice('settings.desktop', (s) => s?.uiScale) ?? defaultScale;
  const isMacos = useSlice('ui.appearance_meta', (m) => m?.isMacos ?? false);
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
            void rpc('settings.desktop_patch', { uiScale: defaultScale }).catch(() => {})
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
            onClick={() => void rpc('settings.desktop_patch', { uiScale: value }).catch(() => {})}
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
  const coverRaw = useSlice('ui.player_track', (tr) => tr?.coverRaw ?? null);
  const cover = useSlice('palette.current', (p) => p?.cover ?? null);
  const artwork = imageProxyUrl(coverRaw, 't200x200');
  const a = cover?.tintPrimary ?? null;
  const b = cover?.tintSecondary ?? null;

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
      <img src={artwork} alt="" className="ap-cover-art" decoding="async" />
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
  const coverTint = useSlice('settings.desktop', (s) => s?.coverTint ?? false);
  const coverAccent = useSlice('settings.desktop', (s) => s?.coverAccent ?? false);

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
          onChange={(v) => void rpc('settings.desktop_patch', { coverTint: v }).catch(() => {})}
        />
      </SettingsRow>
      <SettingsRow title={t('stCoverAccent')} desc={t('stCoverAccentDesc')}>
        <Switch
          checked={coverAccent}
          label={t('stCoverAccent')}
          onChange={(v) => void rpc('settings.desktop_patch', { coverAccent: v }).catch(() => {})}
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const MiniPlayerCard = memo(function MiniPlayerCard() {
  const t = useT();
  const opacity = useSlice('settings.desktop', (s) => s?.miniPlayerOpacity ?? null);
  const solid = useSlice('settings.desktop', (s) => s?.miniPlayerSolid ?? false);
  const stockOpacity = useSlice('ui.perf', (p) => p?.trayStockOpacity);
  const range = useSlice('ui.appearance_meta', (m) => m?.miniPlayerOpacity);

  if (!range) return null;
  const alpha = opacity ?? stockOpacity ?? range.default;
  const percent = Math.round(alpha * 100);

  return (
    <SettingsCard
      title={t('stMiniPlayer')}
      desc={t('apMiniPlayerDesc')}
      icon={<MiniPlayerIcon size={17} />}
    >
      <SettingsBlock>
        <div className="ap-mini-wrap">
          <div className="ap-mini-checker" aria-hidden="true">
            <div
              className={solid ? 'ap-mini-box is-solid' : 'ap-mini-box'}
              style={{ background: `rgb(var(--surface) / ${solid ? 1 : alpha})` }}
            >
              <span className="ap-mini-art" />
              <span className="ap-mini-lines">
                <span className="ap-mini-bar ap-mini-bar--title" style={{ width: '80%' }} />
                <span className="ap-mini-bar" style={{ width: '55%' }} />
              </span>
            </div>
          </div>
          <div className={solid ? 'ap-mini-slider is-dim' : 'ap-mini-slider'} aria-disabled={solid}>
            <div className="ap-mini-slider__head">
              <span>{t('stMiniOpacity')}</span>
              <SettingsChip>{percent}%</SettingsChip>
            </div>
            <SettingsRange
              value={alpha}
              min={range.min}
              max={range.max}
              step={range.step}
              disabled={solid}
              ariaLabel={t('stMiniOpacity')}
              onChange={(v) =>
                void rpc('settings.desktop_patch', {
                  miniPlayerOpacity: Math.round(v * 100) / 100,
                }).catch(() => {})
              }
            />
          </div>
        </div>
      </SettingsBlock>
      <SettingsRow title={t('stMiniSolid')} desc={t('stMiniSolidDesc')}>
        <Switch
          checked={solid}
          label={t('stMiniSolid')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { miniPlayerSolid: v }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});
