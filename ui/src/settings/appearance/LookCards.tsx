import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { AppIconPreset, InterfaceFont, PerfMode } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { CpuIcon, PaletteIcon, SparklesIcon, Switch, TypeIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const EMPTY_ICONS: AppIconPreset[] = [];
const FONTS: ReadonlyArray<{ id: InterfaceFont; label: string }> = [
  { id: 'inter', label: 'Inter' },
  { id: 'manrope', label: 'Manrope' },
  { id: 'onest', label: 'Onest' },
  { id: 'golos', label: 'Golos' },
  { id: 'montserrat', label: 'Montserrat' },
  { id: 'rubik', label: 'Rubik' },
  { id: 'nunito', label: 'Nunito' },
  { id: 'raleway', label: 'Raleway' },
  { id: 'comfortaa', label: 'Comfortaa' },
  { id: 'system', label: 'System' },
  { id: 'custom', label: 'Custom' },
];

const SCALES = [80, 90, 100, 110, 120, 130] as const;

export const AppIconCard = memo(function AppIconCard() {
  const t = useT();
  const choice = useSlice('app_icon.state', (s) => s?.choice ?? 'ember');
  const version = useSlice('app_icon.state', (s) => s?.version ?? 0);
  const presets = useSlice('app_icon.state', (s) => s?.presets ?? EMPTY_ICONS);
  const customAllowed = useSlice('app_icon.state', (s) => s?.customAllowed ?? true);

  return (
    <SettingsCard
      title={t('stAppIcon')}
      desc={t('stAppIconDesc')}
      icon={<SparklesIcon size={17} />}
      action={
        customAllowed ? (
          <SettingsButton
            tone="quiet"
            label={t('stWallpaperAddFile')}
            onClick={() => void rpc('app_icon.pick').catch(() => {})}
          />
        ) : undefined
      }
    >
      <SettingsBlock>
        <div
          data-ui="app-icons"
          role="radiogroup"
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fill, minmax(72px, 1fr))',
            gap: 8,
          }}
        >
          {presets.map((item) => {
            const active = choice === item.id;
            return (
              <button
                key={item.id}
                type="button"
                role="radio"
                aria-checked={active}
                data-ui="app-icon"
                data-value={item.id}
                data-active={active ? 'true' : 'false'}
                className="set-tile"
                style={{ alignItems: 'center', padding: 6 }}
                onClick={() => void rpc('app_icon.set', { id: item.id }).catch(() => {})}
              >
                <img
                  src={`/m/app_icon/${encodeURIComponent(item.id)}?v=${version}`}
                  alt={item.name}
                  style={{ width: 44, height: 44, borderRadius: 10, objectFit: 'cover' }}
                  loading="lazy"
                />
                <span className="set-tile-label" style={{ textAlign: 'center', fontSize: 11 }}>
                  {item.name}
                </span>
              </button>
            );
          })}
        </div>
      </SettingsBlock>
    </SettingsCard>
  );
});

export const FontCard = memo(function FontCard() {
  const t = useT();
  const font = useSlice('settings.desktop', (s) => s?.interfaceFont ?? 'inter');
  const customName = useSlice('settings.desktop', (s) => s?.customFontName ?? '');
  const customFile = useSlice('settings.desktop', (s) => s?.customFontFile ?? '');

  return (
    <SettingsCard title={t('stFontTitle')} desc={t('stFontDesc')} icon={<TypeIcon size={17} />}>
      <SettingsBlock>
        <div className="set-grid-auto">
          {FONTS.map((item) => (
            <button
              key={item.id}
              type="button"
              className="set-tile"
              data-active={font === item.id ? 'true' : 'false'}
              onClick={() =>
                void rpc('settings.desktop_patch', { interfaceFont: item.id }).catch(() => {})
              }
            >
              <span className="set-tile-label" style={{ padding: '6px 8px' }}>
                {item.label}
              </span>
            </button>
          ))}
        </div>
      </SettingsBlock>

      {font === 'custom' && (
        <SettingsRow title={t('stFontCustom')} stacked>
          <div className="set-inline-row">
            <input
              type="text"
              value={customName}
              placeholder="Font family name"
              className="set-input"
              style={{ flex: 1 }}
              onChange={(e) =>
                void rpc('settings.desktop_patch', { customFontName: e.target.value }).catch(
                  () => {},
                )
              }
            />
            <SettingsButton
              label={t('stFontUpload')}
              onClick={() => void rpc('themes.font_pick', null).catch(() => {})}
            />
            {customFile && (
              <SettingsButton
                tone="danger"
                label={t('stThemesRemove')}
                onClick={() => void rpc('themes.font_remove').catch(() => {})}
              />
            )}
          </div>
        </SettingsRow>
      )}
    </SettingsCard>
  );
});

export const UiScaleCard = memo(function UiScaleCard() {
  const t = useT();
  const scale = useSlice('settings.desktop', (s) => s?.uiScale ?? 100);
  return (
    <SettingsCard
      title={t('stUiScale')}
      desc={t('stUiScaleDesc')}
      icon={<TypeIcon size={17} />}
      action={
        scale !== 100 ? (
          <SettingsButton
            tone="quiet"
            label="100%"
            onClick={() => void rpc('settings.desktop_patch', { uiScale: 100 }).catch(() => {})}
          />
        ) : undefined
      }
    >
      <SettingsRow title={t('stUiScale')}>
        <SettingsSegmented
          value={String(scale)}
          options={SCALES.map((s) => ({ id: String(s), label: `${s}%` }))}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { uiScale: Number(v) }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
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
      <SettingsRow title={t('stCoverTint')} desc={t('stCoverTintDesc')}>
        <Switch
          checked={coverTint}
          label={t('stCoverTint')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { coverTint: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stCoverAccent')} desc={t('stCoverAccentDesc')}>
        <Switch
          checked={coverAccent}
          label={t('stCoverAccent')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { coverAccent: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const MiniPlayerCard = memo(function MiniPlayerCard() {
  const t = useT();
  const trayAvail = useSlice('tray.status', (s) => s?.available ?? true);
  const opacity = useSlice('settings.desktop', (s) => s?.miniPlayerOpacity ?? 0.92);
  const solid = useSlice('settings.desktop', (s) => s?.miniPlayerSolid ?? false);
  if (!trayAvail) return null;

  return (
    <SettingsCard title={t('stMiniPlayer')} icon={<SparklesIcon size={17} />}>
      <SettingsRow title={t('stMiniOpacity')} value={`${Math.round(opacity * 100)}%`} stacked>
        <SettingsRange
          value={opacity}
          min={0.1}
          max={1}
          step={0.05}
          ariaLabel={t('stMiniOpacity')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { miniPlayerOpacity: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stMiniSolid')} desc={t('stMiniSolidDesc')}>
        <Switch
          checked={solid}
          label={t('stMiniSolid')}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { miniPlayerSolid: next }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});

export const PerformanceCard = memo(function PerformanceCard() {
  const t = useT();
  const perf = useSlice('settings.desktop', (s) => s?.perfMode ?? 'beauty');
  const rmSupported = useSlice('render_mode.state', (r) => r?.supported ?? false);
  const softRender = useSlice('render_mode.state', (r) => r?.softwareRendering ?? false);
  const restartReq = useSlice('render_mode.state', (r) => r?.restartRequired ?? false);

  const modes: ReadonlyArray<{ id: PerfMode; label: string }> = [
    { id: 'light', label: t('stPerfLight') },
    { id: 'medium', label: t('stPerfMedium') },
    { id: 'beauty', label: t('stPerfBeauty') },
  ];

  return (
    <SettingsCard title={t('stPerfTitle')} desc={t('stPerfDesc')} icon={<CpuIcon size={17} />}>
      <SettingsRow title={t('stPerfTitle')}>
        <SettingsSegmented
          value={perf}
          options={modes}
          onChange={(mode) => void rpc('settings.desktop_set_perf_mode', { mode }).catch(() => {})}
        />
      </SettingsRow>
      {rmSupported && (
        <SettingsRow title={t('stSoftRender')} desc={t('stSoftRenderDesc')}>
          <div className="set-inline-row">
            {restartReq && (
              <SettingsButton
                tone="accent"
                label={t('stRestartNow')}
                onClick={() => void rpc('render_mode.restart').catch(() => {})}
              />
            )}
            <Switch
              checked={softRender}
              label={t('stSoftRender')}
              onChange={(next) =>
                void rpc('render_mode.set', { softwareRendering: next }).catch(() => {})
              }
            />
          </div>
        </SettingsRow>
      )}
    </SettingsCard>
  );
});
