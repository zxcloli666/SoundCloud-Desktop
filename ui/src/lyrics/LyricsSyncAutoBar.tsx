import { memo, useState } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import { useT } from '../i18n';
import { openSettings } from '../settings/openSettings';
import { AlertCircleIcon, Button, CpuIcon, IconButton, SettingsIcon, Switch } from '../ui';

export const LyricsSyncAutoBar = memo(function LyricsSyncAutoBar() {
  const t = useT();
  const caps = useCapabilities();
  const autoEnabled = useSlice('settings.desktop', (s) => s?.lyrics_local_autosync ?? true);
  const modelState = useSlice('lyrics_align.model', (m) => m?.state ?? 'missing');
  const pausedHighLoad = useSlice(
    'lyrics_align.jobs',
    (j) => j?.auto_paused_reason === 'high_load',
  );
  const cpuPct = useSlice('lyrics_align.jobs', (j) => j?.load?.cpu_percent ?? null);
  const gpuPct = useSlice('lyrics_align.jobs', (j) => j?.load?.gpu_percent ?? null);
  const [confirming, setConfirming] = useState(false);

  if (!caps.lyrics_align) return null;

  const toggle = (next: boolean) => {
    if (next) {
      setConfirming(true);
      return;
    }
    setConfirming(false);
    void rpc('settings.desktop_patch', { lyrics_local_autosync: false }).catch(() => {});
  };

  const confirmEnable = () => {
    setConfirming(false);
    void rpc('settings.desktop_patch', { lyrics_local_autosync: true }).catch(() => {});
  };

  const openAudioSettings = () => {
    void rpc('ui.lyrics_sync_close').catch(() => {});
    openSettings('audio');
  };

  const modelReady = modelState === 'ready';
  const loadChip =
    autoEnabled && modelReady && pausedHighLoad && cpuPct !== null
      ? gpuPct !== null
        ? t('lySyncPausedCpuGpu', { cpu: Math.round(cpuPct), gpu: Math.round(gpuPct) })
        : t('lySyncPausedCpu', { cpu: Math.round(cpuPct) })
      : null;

  return (
    <div data-ui="lyrics-sync-auto" className="ly-sync-auto">
      <div className="ly-sync-auto__row">
        <div className="ly-sync-auto__info">
          <div className="ly-sync-auto__head">
            <span className="ly-sync-auto__title">{t('lySyncAutoTitle')}</span>
            {autoEnabled && !modelReady && modelState !== 'downloading' && (
              <span className="ly-sync-badge">{t('lySyncAutoNeedsModel')}</span>
            )}
            {loadChip && (
              <span className="ly-sync-badge is-warn">
                <CpuIcon size={10} />
                <span>{loadChip}</span>
              </span>
            )}
          </div>
          <p className="ly-sync-auto__desc">{t('lySyncAutoDesc')}</p>
        </div>

        <div className="ly-sync-auto__ctrl">
          <Switch checked={autoEnabled} label={t('lySyncAutoTitle')} onChange={toggle} />
          <IconButton
            variant="ghost"
            size="sm"
            aria-label={t('navSettings')}
            title={t('navSettings')}
            icon={<SettingsIcon size={13} />}
            onClick={openAudioSettings}
          />
        </div>
      </div>

      {confirming && (
        <div className="ly-sync-confirm" role="alert">
          <span className="ly-sync-warn__icon" aria-hidden="true">
            <AlertCircleIcon size={14} />
          </span>
          <div className="ly-sync-confirm__body">
            <span>{t('lySyncAutoWarn')}</span>
            <div className="ly-sync-confirm__acts">
              <Button variant="primary" size="xs" onClick={confirmEnable}>
                {t('lySyncAutoEnable')}
              </Button>
              <Button variant="ghost" size="xs" onClick={() => setConfirming(false)}>
                {t('cancel')}
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
});
