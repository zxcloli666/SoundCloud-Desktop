import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { type MessageKey, useT } from '../../i18n';
import { ImageIcon, RotateCcwIcon, SafeImg } from '../../ui';
import { SettingsBlock, SettingsButton, SettingsCard } from '../primitives';

const ICON_LABELS: Record<string, MessageKey> = {
  ember: 'apIconEmber',
  mono: 'apIconMono',
  glass: 'apIconGlass',
  dusk: 'apIconDusk',
  wave: 'apIconWave',
  porcelain: 'apIconPorcelain',
  sakura: 'apIconSakura',
  vinyl: 'apIconVinyl',
  aurora: 'apIconAurora',
  neon: 'apIconNeon',
  moon: 'apIconMoon',
  holo: 'apIconHolo',
  paper: 'apIconPaper',
  pixel: 'apIconPixel',
  jelly: 'apIconJelly',
  gold: 'apIconGold',
  phones: 'apIconPhones',
  cat: 'apIconCat',
  synthwave: 'apIconSynthwave',
  cassette: 'apIconCassette',
  classic: 'apIconClassic',
  frost: 'apIconFrost',
  polar_night: 'apIconPolarNight',
};

function iconLabel(id: string, t: (key: MessageKey) => string): string {
  if (id === 'custom') return t('apAppIconCustom');
  const key = ICON_LABELS[id];
  return key ? t(key) : id;
}

export const AppIconCard = memo(function AppIconCard() {
  const t = useT();
  const state = useSlice('app_icon.state', (v) => v);
  const isMacos = useSlice('ui.appearance_meta', (m) => m?.isMacos ?? false);
  const choice = state?.choice ?? 'ember';
  const version = state?.version ?? 0;
  const presets = state?.presets ?? [];
  const customAllowed = state?.customAllowed ?? false;
  const isCustom = choice === 'custom';

  return (
    <SettingsCard
      title={t('stAppIcon')}
      desc={t('stAppIconDesc')}
      info={isMacos ? t('apAppIconDock') : undefined}
      icon={<ImageIcon size={17} />}
      action={<span className="set-muted">{iconLabel(choice, t)}</span>}
    >
      <SettingsBlock>
        <div
          role="radiogroup"
          aria-label={t('stAppIcon')}
          data-ui="app-icons"
          className="ap-icon-grid"
        >
          {presets.map((preset) => {
            const label = iconLabel(preset.id, t) || preset.name;
            return (
              <button
                key={preset.id}
                type="button"
                role="radio"
                aria-checked={choice === preset.id}
                aria-label={label}
                title={label}
                data-ui="app-icon"
                className="ap-icon-tile"
                onClick={() => void rpc('app_icon.set', { id: preset.id }).catch(() => {})}
              >
                <SafeImg
                  src={`/m/app_icon/${preset.id}.webp`}
                  alt=""
                  draggable={false}
                  decoding="async"
                  fallback={<ImageIcon size={18} />}
                />
              </button>
            );
          })}
          {isCustom && (
            <button
              type="button"
              role="radio"
              aria-checked
              aria-label={t('apAppIconCustom')}
              title={t('apAppIconCustom')}
              data-ui="app-icon"
              className="ap-icon-tile"
              onClick={() => void rpc('app_icon.pick').catch(() => {})}
            >
              <SafeImg
                src={`/m/app_icon/current?v=${version}`}
                alt=""
                draggable={false}
                decoding="async"
                fallback={<ImageIcon size={18} />}
              />
            </button>
          )}
        </div>
        {customAllowed && (
          <div className="set-inline-row" style={{ marginTop: 12 }}>
            <SettingsButton
              label={t('apAppIconChoose')}
              onClick={() => void rpc('app_icon.pick').catch(() => {})}
            />
            {isCustom && (
              <SettingsButton
                tone="quiet"
                icon={<RotateCcwIcon size={13} />}
                label={t('apAppIconReset')}
                onClick={() => void rpc('app_icon.reset').catch(() => {})}
              />
            )}
          </div>
        )}
      </SettingsBlock>
    </SettingsCard>
  );
});
