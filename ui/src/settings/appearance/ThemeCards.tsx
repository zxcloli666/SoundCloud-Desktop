import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { Scheme, ThemePreset } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { PaletteIcon } from '../../ui';
import {
  SettingsBlock,
  SettingsButton,
  SettingsCard,
  SettingsChip,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

const PRESETS: ReadonlyArray<{ id: ThemePreset; label: string; accent: string; bg: string }> = [
  { id: 'soundcloud', label: 'SoundCloud', accent: '#ff5500', bg: '#08080a' },
  { id: 'dark', label: 'Carbon', accent: '#a1a1aa', bg: '#09090b' },
  { id: 'neon', label: 'Neon', accent: '#c084fc', bg: '#0a0714' },
  { id: 'forest', label: 'Forest', accent: '#34d399', bg: '#06110d' },
  { id: 'crimson', label: 'Crimson', accent: '#fb7185', bg: '#13070b' },
  { id: 'custom', label: 'Custom', accent: '#38bdf8', bg: '#080b12' },
];

const SWATCHES = [
  '#ff5500',
  '#f97316',
  '#ef4444',
  '#ec4899',
  '#a855f7',
  '#6366f1',
  '#3b82f6',
  '#06b6d4',
  '#10b981',
  '#eab308',
] as const;

export const ThemeCard = memo(function ThemeCard() {
  const t = useT();
  const scheme = useSlice('settings.desktop', (s) => s?.scheme ?? 'dark');
  const preset = useSlice('settings.desktop', (s) => s?.themePreset ?? 'soundcloud');
  const accent = useSlice('settings.desktop', (s) => s?.accentColor ?? '#ff5500');
  const bg = useSlice('settings.desktop', (s) => s?.bgPrimary ?? '#08080a');
  const fromTheme = useSlice('themes.look', (l) => l?.fromTheme ?? false);

  const schemeOptions: ReadonlyArray<{ id: Scheme; label: string }> = [
    { id: 'dark', label: t('stSchemeDark') },
    { id: 'white', label: t('stSchemeWhite') },
    { id: 'system', label: t('stSchemeSystem') },
  ];

  return (
    <SettingsCard
      title={t('stColors')}
      icon={<PaletteIcon size={17} />}
      action={
        <SettingsButton
          tone="quiet"
          label={t('sndEqReset')}
          onClick={() => {
            void rpc('themes.deactivate').catch(() => {});
            void rpc('settings.desktop_reset_theme').catch(() => {});
          }}
        />
      }
    >
      {fromTheme && (
        <SettingsBlock>
          <SettingsChip tone="accent">{t('stThemesActive')}</SettingsChip>
        </SettingsBlock>
      )}

      <SettingsRow title={t('stScheme')}>
        <SettingsSegmented
          value={scheme}
          options={schemeOptions}
          onChange={(next) => void rpc('settings.desktop_patch', { scheme: next }).catch(() => {})}
        />
      </SettingsRow>

      <SettingsRow title={t('stThemePreset')} stacked>
        <div className="set-grid-3">
          {PRESETS.map((item) => (
            <button
              key={item.id}
              type="button"
              className="set-tile"
              data-active={preset === item.id ? 'true' : 'false'}
              onClick={() =>
                void rpc('settings.desktop_set_theme_preset', { preset: item.id }).catch(() => {})
              }
            >
              <div
                className="set-tile-art"
                style={{
                  height: 40,
                  aspectRatio: 'auto',
                  background: `linear-gradient(135deg, ${item.bg} 45%, ${item.accent} 100%)`,
                }}
              />
              <span className="set-tile-label">{item.label}</span>
            </button>
          ))}
        </div>
      </SettingsRow>

      <SettingsRow title={t('stAccentColor')}>
        <div className="set-inline-row">
          {SWATCHES.map((hex) => (
            <button
              key={hex}
              type="button"
              aria-label={hex}
              onClick={() =>
                void rpc('settings.desktop_set_accent_color', { color: hex }).catch(() => {})
              }
              style={{
                width: 24,
                height: 24,
                borderRadius: 999,
                border:
                  accent.toLowerCase() === hex
                    ? '2px solid rgb(var(--ink))'
                    : '1px solid transparent',
                background: hex,
                cursor: 'pointer',
              }}
            />
          ))}
          <input
            type="color"
            value={accent}
            aria-label={t('stAccentColor')}
            onChange={(e) =>
              void rpc('settings.desktop_set_accent_color', { color: e.target.value }).catch(
                () => {},
              )
            }
            style={{
              width: 28,
              height: 24,
              border: 0,
              background: 'transparent',
              cursor: 'pointer',
            }}
          />
          <input
            type="color"
            value={bg}
            aria-label="Background"
            onChange={(e) =>
              void rpc('settings.desktop_set_bg_primary', { color: e.target.value }).catch(() => {})
            }
            style={{
              width: 28,
              height: 24,
              border: 0,
              background: 'transparent',
              cursor: 'pointer',
            }}
          />
        </div>
      </SettingsRow>
    </SettingsCard>
  );
});
