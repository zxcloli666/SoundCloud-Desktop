import { memo, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import type { PresetMetaView, ThemePreset } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { PaletteIcon, PlusIcon, RotateCcwIcon } from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';
import { SchemePicker } from './SchemePicker';
import { ThemeOverrideRow } from './ThemeOverrideRow';

const EMPTY_PRESETS: PresetMetaView[] = [];
const EMPTY_ACCENTS: string[] = [];

const PRESET_LABELS: Record<Exclude<ThemePreset, 'custom'>, MessageKey> = {
  soundcloud: 'apThemeSoundcloud',
  dark: 'apThemeDark',
  neon: 'apThemeNeon',
  forest: 'apThemeForest',
  crimson: 'apThemeCrimson',
};

export const ThemeCard = memo(function ThemeCard() {
  const t = useT();
  const preset = useSlice('settings.desktop', (s) => s?.theme_preset ?? 'soundcloud');
  const defaultAccent = useSlice('ui.appearance_meta', (m) => m?.default_accent ?? '');
  const accent = useSlice('settings.desktop', (s) => s?.accent_color) ?? defaultAccent;
  const overrideName = useSlice('themes.look', (l) => l?.from_theme ?? null);
  const presets = useSlice('ui.appearance_meta', (m) => m?.presets ?? EMPTY_PRESETS);
  const accents = useSlice('ui.appearance_meta', (m) => m?.accents ?? EMPTY_ACCENTS);
  const colorRef = useRef<HTMLInputElement>(null);

  const resetAll = () => {
    void rpc('settings.desktop_reset_theme').catch(() => {});
    void rpc('themes.deactivate').catch(() => {});
  };

  return (
    <SettingsCard
      title={t('stColors')}
      icon={<PaletteIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          icon={<RotateCcwIcon size={13} />}
          label={t('apResetDefaults')}
          onClick={resetAll}
        />
      }
    >
      {overrideName && <ThemeOverrideRow label={t('apThemesColorsFrom', { name: overrideName })} />}

      <SchemePicker />

      <SettingsRow title={t('stThemePreset')} stacked>
        <div className="ap-preset-grid">
          {presets.map((item) => {
            if (item.id === 'custom') return null;
            return (
              <button
                key={item.id}
                type="button"
                data-active={preset === item.id ? 'true' : 'false'}
                aria-pressed={preset === item.id}
                onClick={() =>
                  void rpc('settings.desktop_set_theme_preset', { preset: item.id }).catch(() => {})
                }
                className="set-tile"
              >
                <span className="set-tile-art ap-preset-art" style={{ backgroundColor: item.bg }}>
                  <span className="ap-preset-dot" style={{ backgroundColor: item.accent }} />
                  <span className="ap-preset-bar" style={{ backgroundColor: item.card }} />
                </span>
                <span className="set-tile-label" style={{ textAlign: 'center' }}>
                  {t(PRESET_LABELS[item.id])}
                </span>
              </button>
            );
          })}
          <button
            type="button"
            data-active={preset === 'custom' ? 'true' : 'false'}
            aria-pressed={preset === 'custom'}
            onClick={() => {
              void rpc('settings.desktop_set_theme_preset', { preset: 'custom' }).catch(() => {});
              colorRef.current?.click();
            }}
            className="set-tile"
          >
            <span className="set-tile-art ap-preset-art ap-preset-art--custom">
              <PlusIcon size={16} />
            </span>
            <span className="set-tile-label" style={{ textAlign: 'center' }}>
              {t('apThemeCustom')}
            </span>
          </button>
        </div>
      </SettingsRow>

      {preset === 'custom' && (
        <SettingsRow title={t('stAccentColor')} stacked>
          <div className="ap-swatch-row">
            {accents.map((color) => (
              <button
                key={color}
                type="button"
                aria-label={color}
                aria-pressed={accent === color}
                className={accent === color ? 'ap-swatch is-active' : 'ap-swatch'}
                style={{ backgroundColor: color }}
                onClick={() =>
                  void rpc('settings.desktop_set_accent_color', { color }).catch(() => {})
                }
              />
            ))}
            <button
              type="button"
              aria-label={t('apThemeCustom')}
              className="ap-swatch ap-swatch--add"
              onClick={() => colorRef.current?.click()}
            >
              <PlusIcon size={13} />
            </button>
          </div>
        </SettingsRow>
      )}

      <input
        ref={colorRef}
        type="color"
        value={accent}
        onChange={(e) =>
          void rpc('settings.desktop_set_accent_color', { color: e.target.value }).catch(() => {})
        }
        className="ap-sr-only"
      />
    </SettingsCard>
  );
});
