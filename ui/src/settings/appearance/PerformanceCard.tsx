import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { PerfMode } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import { CpuIcon, LoaderIcon, RefreshIcon, Switch } from '../../ui';
import { SettingsButton, SettingsCard, SettingsRow } from '../primitives';

const PERF_MODES: ReadonlyArray<{
  id: PerfMode;
  labelKey: MessageKey;
  descKey: MessageKey;
  orbBlur: number;
  motes: number;
}> = [
  { id: 'light', labelKey: 'stPerfLight', descKey: 'apPerfLightDesc', orbBlur: 0, motes: 0 },
  { id: 'medium', labelKey: 'stPerfMedium', descKey: 'apPerfMediumDesc', orbBlur: 9, motes: 2 },
  { id: 'beauty', labelKey: 'stPerfBeauty', descKey: 'apPerfBeautyDesc', orbBlur: 18, motes: 4 },
];

const PerfPreview = memo(function PerfPreview({
  orbBlur,
  motes,
}: {
  orbBlur: number;
  motes: number;
}) {
  return (
    <span data-scheme="dark" className="set-tile-art ap-perf-art">
      {orbBlur > 0 && <span className="ap-perf-orb" style={{ filter: `blur(${orbBlur}px)` }} />}
      {Array.from({ length: motes }, (_, i) => (
        <span
          key={i}
          className="ap-perf-mote"
          style={{ left: `${18 + i * 22}%`, top: `${26 + ((i * 37) % 40)}%` }}
        />
      ))}
      <span
        className="ap-perf-bar"
        style={{ background: orbBlur > 0 ? 'rgb(var(--ink) / 0.08)' : 'rgb(var(--ink) / 0.03)' }}
      />
    </span>
  );
});

const SoftwareRenderingRow = memo(function SoftwareRenderingRow({
  perfMode,
}: {
  perfMode: PerfMode;
}) {
  const t = useT();
  const renderMode = useSlice('render_mode.state', (v) => v);
  const saving = useSlice('ui.appearance_actions', (a) => a?.render_mode_saving ?? false);
  const restarting = useSlice('ui.appearance_actions', (a) => a?.render_mode_restarting ?? false);

  if (!renderMode?.supported) return null;

  return (
    <>
      <SettingsRow title={t('stSoftRender')} info={t('stSoftRenderDesc')}>
        <Switch
          checked={renderMode.software_rendering}
          disabled={saving}
          label={t('stSoftRender')}
          onChange={(software) =>
            void rpc('ui.appearance_render_mode_set', { software }).catch(() => {})
          }
        />
      </SettingsRow>

      {renderMode.restart_required && (
        <div className="ap-override">
          <span className="ap-override__icon">
            <RefreshIcon size={14} />
          </span>
          <span className="ap-override__text">{t('apSoftRenderRestart')}</span>
          <SettingsButton
            tone="accent"
            disabled={restarting}
            icon={restarting ? <LoaderIcon size={12} className="ap-spin" /> : undefined}
            label={t('stRestartNow')}
            onClick={() => void rpc('ui.appearance_render_mode_restart').catch(() => {})}
          />
        </div>
      )}

      {renderMode.software_rendering && perfMode !== 'light' && (
        <div className="ap-row-between">
          <span className="set-muted" style={{ flex: 1 }}>
            {t('apSoftRenderLightHint')}
          </span>
          <SettingsButton
            label={t('apUseLightMode')}
            onClick={() =>
              void rpc('settings.desktop_set_perf_mode', { mode: 'light' }).catch(() => {})
            }
          />
        </div>
      )}
    </>
  );
});

export const PerformanceCard = memo(function PerformanceCard() {
  const t = useT();
  const mode = useSlice('settings.desktop', (s) => s?.perf_mode ?? 'beauty');

  return (
    <SettingsCard title={t('stPerfTitle')} desc={t('stPerfDesc')} icon={<CpuIcon size={17} />}>
      <div className="set-grid-3">
        {PERF_MODES.map((item) => (
          <button
            key={item.id}
            type="button"
            data-active={mode === item.id ? 'true' : 'false'}
            aria-pressed={mode === item.id}
            onClick={() =>
              void rpc('settings.desktop_set_perf_mode', { mode: item.id }).catch(() => {})
            }
            className="set-tile"
          >
            <PerfPreview orbBlur={item.orbBlur} motes={item.motes} />
            <span className="set-tile-label">{t(item.labelKey)}</span>
            <span className="ap-perf-desc">{t(item.descKey)}</span>
          </button>
        ))}
      </div>
      <SoftwareRenderingRow perfMode={mode} />
    </SettingsCard>
  );
});
