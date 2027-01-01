import { memo, useCallback, useState } from 'react';
import { RpcFailure, rpc, useMobileUi, useSlice } from '../../core';
import { type MessageKey, useT } from '../../i18n';
import {
  AlertCircleIcon,
  CheckIcon,
  CloseIcon,
  ImageIcon,
  LoaderIcon,
  RotateCcwIcon,
  SafeImg,
  UploadIcon,
} from '../../ui';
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

function formatError(err: unknown): string | null {
  if (err instanceof RpcFailure) {
    if (err.code === 'busy') return null;
    return err.message || null;
  }
  return err instanceof Error && err.message ? err.message : null;
}

export const AppIconCard = memo(function AppIconCard() {
  const t = useT();
  const mobile = useMobileUi();
  const state = useSlice('app_icon.state', (v) => v);
  const [pendingId, setPendingId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const choice = state?.choice ?? 'ember';
  const version = state?.version ?? 0;
  const presets = state?.presets ?? [];
  const customAllowed = state?.custom_allowed ?? false;
  const persistence = state?.persistence ?? 'persistent';
  const isCustom = choice === 'custom';

  const info =
    persistence === 'runtime_only'
      ? state?.texts.dock || t('apAppIconDock')
      : persistence === 'sandbox_managed'
        ? state?.texts.sandbox || undefined
        : undefined;

  const runAction = useCallback(async (id: string, task: () => Promise<unknown>) => {
    setError(null);
    setPendingId(id);
    try {
      await task();
    } catch (err) {
      const msg = formatError(err);
      if (msg) setError(msg);
    } finally {
      setPendingId((cur) => (cur === id ? null : cur));
    }
  }, []);

  const selectPreset = useCallback(
    (id: string) => {
      if (pendingId !== null) return;
      void runAction(id, () => rpc('app_icon.set', { id }));
    },
    [pendingId, runAction],
  );

  const pickCustom = useCallback(() => {
    if (pendingId !== null) return;
    void runAction('custom', () => rpc('app_icon.pick'));
  }, [pendingId, runAction]);

  const resetIcon = useCallback(() => {
    if (pendingId !== null) return;
    void runAction('ember', () => rpc('app_icon.reset'));
  }, [pendingId, runAction]);

  return (
    <SettingsCard
      title={t('stAppIcon')}
      desc={t(mobile ? 'apAppIconMobileDesc' : 'stAppIconDesc')}
      info={info}
      icon={<ImageIcon size={17} />}
      action={<span className="set-muted">{iconLabel(choice, t)}</span>}
    >
      <SettingsBlock>
        <div
          role="radiogroup"
          aria-label={t('stAppIcon')}
          aria-busy={pendingId !== null}
          data-ui="app-icons"
          className="ap-icon-grid"
        >
          {presets.map((preset) => {
            const label = iconLabel(preset.id, t) || preset.name;
            const active = choice === preset.id;
            const busy = pendingId === preset.id;
            return (
              <button
                key={preset.id}
                type="button"
                role="radio"
                aria-checked={active}
                aria-label={label}
                title={label}
                disabled={pendingId !== null}
                data-ui="app-icon"
                data-busy={busy ? 'true' : undefined}
                className="ap-icon-tile"
                onClick={() => selectPreset(preset.id)}
              >
                <SafeImg
                  src={`/m/app_icon/${preset.id}.webp`}
                  alt=""
                  draggable={false}
                  decoding="async"
                  fallback={<ImageIcon size={18} />}
                />
                {busy ? (
                  <span className="ap-icon-tile__badge is-busy" aria-hidden="true">
                    <LoaderIcon size={11} />
                  </span>
                ) : active ? (
                  <span className="ap-icon-tile__badge" aria-hidden="true">
                    <CheckIcon size={10} />
                  </span>
                ) : null}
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
              disabled={pendingId !== null}
              data-ui="app-icon"
              data-busy={pendingId === 'custom' ? 'true' : undefined}
              className="ap-icon-tile"
              onClick={pickCustom}
            >
              <SafeImg
                src={`/m/app_icon/current?v=${version}`}
                alt=""
                draggable={false}
                decoding="async"
                fallback={<ImageIcon size={18} />}
              />
              {pendingId === 'custom' ? (
                <span className="ap-icon-tile__badge is-busy" aria-hidden="true">
                  <LoaderIcon size={11} />
                </span>
              ) : (
                <span className="ap-icon-tile__badge" aria-hidden="true">
                  <CheckIcon size={10} />
                </span>
              )}
            </button>
          )}
        </div>
        {error && (
          <div className="set-notice ap-icon-error" data-tone="bad" role="alert">
            <span className="set-notice__icon">
              <AlertCircleIcon size={15} />
            </span>
            <div className="set-notice__body">{error}</div>
            <button
              type="button"
              className="ap-icon-error__close"
              aria-label={t('apThemesDismissError')}
              onClick={() => setError(null)}
            >
              <CloseIcon size={12} />
            </button>
          </div>
        )}
        {customAllowed && (
          <div className="set-inline-row" style={{ marginTop: 12 }}>
            <SettingsButton
              icon={<UploadIcon size={13} />}
              label={t('apAppIconChoose')}
              disabled={pendingId !== null}
              onClick={pickCustom}
            />
            {isCustom && (
              <SettingsButton
                tone="quiet"
                icon={<RotateCcwIcon size={13} />}
                label={t('apAppIconReset')}
                disabled={pendingId !== null}
                onClick={resetIcon}
              />
            )}
          </div>
        )}
      </SettingsBlock>
    </SettingsCard>
  );
});
