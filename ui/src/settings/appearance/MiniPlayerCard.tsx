import { memo, useMemo } from 'react';
import { rpc, useSlice } from '../../core';
import type { MiniPlayerGameLook, MiniPlayerMode } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { AlertCircleIcon, MiniPlayerIcon, Switch } from '../../ui';
import {
  type SegmentOption,
  SettingsBlock,
  SettingsCard,
  SettingsChip,
  SettingsRange,
  SettingsRow,
  SettingsSegmented,
} from '../primitives';

export const MiniPlayerCard = memo(function MiniPlayerCard() {
  const t = useT();
  const opacity = useSlice('settings.desktop', (s) => s?.mini_player_opacity ?? null);
  const solid = useSlice('settings.desktop', (s) => s?.mini_player_solid ?? false);
  const mode = useSlice('settings.desktop', (s) => s?.mini_player_mode ?? 'normal');
  const gameLook = useSlice('settings.desktop', (s) => s?.mini_player_game_look ?? 'compact');
  const gameAnimations = useSlice(
    'settings.desktop',
    (s) => s?.mini_player_game_animations ?? false,
  );
  const karaoke = useSlice('settings.desktop', (s) => s?.mini_player_karaoke ?? false);
  const hideClickBorder = useSlice(
    'settings.desktop',
    (s) => s?.hide_click_through_border ?? false,
  );
  const onTopAvailable = useSlice('miniplayer.status', (s) => s?.on_top_available ?? true);
  const onTopReason = useSlice('miniplayer.status', (s) => s?.on_top_unavailable_reason ?? null);
  const stockOpacity = useSlice('ui.perf', (p) => p?.tray_stock_opacity);
  const range = useSlice('ui.appearance_meta', (m) => m?.mini_player_opacity);

  const modeOptions = useMemo<ReadonlyArray<SegmentOption<MiniPlayerMode>>>(
    () => [
      { id: 'normal', label: t('stMiniModeNormal') },
      { id: 'game', label: t('stMiniModeGame') },
    ],
    [t],
  );

  const lookOptions = useMemo<ReadonlyArray<SegmentOption<MiniPlayerGameLook>>>(
    () => [
      { id: 'compact', label: t('stMiniGameLookCompact') },
      { id: 'full', label: t('stMiniGameLookFull') },
    ],
    [t],
  );

  if (!range) return null;
  const alpha = opacity ?? stockOpacity ?? range.default;
  const percent = Math.round(alpha * 100);

  return (
    <SettingsCard
      title={t('stMiniPlayer')}
      desc={t('apMiniPlayerDesc')}
      icon={<MiniPlayerIcon size={17} />}
    >
      <SettingsRow title={t('stMiniMode')} desc={t('stMiniModeDesc')}>
        <SettingsSegmented
          value={mode}
          options={modeOptions}
          onChange={(next) => void rpc('miniplayer.set_mode', { mode: next }).catch(() => {})}
        />
      </SettingsRow>
      {!onTopAvailable && (
        <div className="set-notice">
          <span className="set-notice__icon">
            <AlertCircleIcon size={15} />
          </span>
          <div className="set-notice__body">
            <span className="set-notice__title">{t('stMiniNoOnTopTitle')}</span>
            <span>{onTopReason || t('stMiniNoOnTopDesc')}</span>
          </div>
        </div>
      )}
      <SettingsRow title={t('stMiniGameLook')} desc={t('stMiniGameLookDesc')}>
        <SettingsSegmented
          value={gameLook}
          options={lookOptions}
          onChange={(next) =>
            void rpc('settings.desktop_patch', { mini_player_game_look: next }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stMiniGameAnim')} desc={t('stMiniGameAnimDesc')}>
        <Switch
          checked={gameAnimations}
          label={t('stMiniGameAnim')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { mini_player_game_animations: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsBlock>
        <div className="ap-mini-wrap">
          <div className="ap-mini-checker" aria-hidden="true">
            <div
              className={solid ? 'ap-mini-box is-solid' : 'ap-mini-box'}
              style={{
                background: `rgb(var(--surface) / ${solid ? 1 : alpha})`,
                borderColor: solid
                  ? undefined
                  : `rgb(var(--ink) / ${(0.14 * Math.min(1, alpha / 0.35)).toFixed(3)})`,
              }}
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
                  mini_player_opacity: Math.round(v * 100) / 100,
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
            void rpc('settings.desktop_patch', { mini_player_solid: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stMiniKaraoke')} desc={t('stMiniKaraokeDesc')}>
        <Switch
          checked={karaoke}
          label={t('stMiniKaraoke')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { mini_player_karaoke: v }).catch(() => {})
          }
        />
      </SettingsRow>
      <SettingsRow title={t('stMiniHideClickBorder')} desc={t('stMiniHideClickBorderDesc')}>
        <Switch
          checked={hideClickBorder}
          label={t('stMiniHideClickBorder')}
          onChange={(v) =>
            void rpc('settings.desktop_patch', { hide_click_through_border: v }).catch(() => {})
          }
        />
      </SettingsRow>
    </SettingsCard>
  );
});
