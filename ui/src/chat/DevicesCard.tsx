import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatDeviceActionKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import { SettingsCard } from '../settings/primitives';
import { Button, LockIcon, MonitorSmartphoneIcon, RefreshIcon, Skeleton } from '../ui';
import { HistoryRing } from './DeviceGlyph';
import { DeviceRow } from './DeviceRow';
import { deviceErrorKey, formatSpanParts } from './format';

export const DeviceLimitBars = memo(function DeviceLimitBars({
  used,
  max,
}: {
  used: number;
  max: number;
}) {
  const t = useT();
  const full = used >= max;
  const total = Math.min(max, 32);

  return (
    <div className="ch-dev-limit" title={t('chDevListLimit', { count: used, max })}>
      <div className="ch-dev-limit__bars" aria-hidden="true">
        {Array.from({ length: total }, (_, idx) => (
          <span
            key={idx}
            className={
              idx < used
                ? full
                  ? 'ch-dev-limit__slot is-full'
                  : 'ch-dev-limit__slot is-used'
                : 'ch-dev-limit__slot'
            }
          />
        ))}
      </div>
      <span className="ch-dev-limit__text">
        {used}/{max}
      </span>
    </div>
  );
});

export const DevicesCard = memo(function DevicesCard() {
  const t = useT();
  const view = useSlice('ui.chat_devices', (d) => d);

  const refresh = useCallback(() => {
    void rpc('ui.chat_devices_refresh').catch(() => {});
  }, []);

  useEffect(() => {
    void rpc('ui.chat_devices_mount', { active: true }).catch(() => {});
    refresh();
    return () => {
      void rpc('ui.chat_devices_mount', { active: false }).catch(() => {});
    };
  }, [refresh]);

  const run = useCallback((id: string, kind: ChatDeviceActionKind, isCurrent: boolean) => {
    void rpc('ui.chat_device_act', { id, kind, is_current: isCurrent }).catch(() => {});
  }, []);

  const loadFailed = view?.load_failed ?? false;
  const locked = view?.busy_device !== null && view?.busy_device !== undefined;
  const young = view?.young && !view.young.expired ? view.young : null;

  return (
    <SettingsCard
      title={t('chDevListTitle')}
      icon={<MonitorSmartphoneIcon size={17} />}
      action={
        view?.loaded ? (
          <DeviceLimitBars used={view.active_count} max={view.max_devices} />
        ) : undefined
      }
    >
      {loadFailed && !view?.devices.length && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 12,
          }}
        >
          <p className="ch-card__sub">{t('chDevListLoadFailed')}</p>
          <Button variant="default" size="xs" icon={<RefreshIcon size={12} />} onClick={refresh}>
            {t('chDevListRetry')}
          </Button>
        </div>
      )}
      {!view?.loaded && !loadFailed && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          {[0, 1, 2].map((i) => (
            <div
              key={i}
              style={{ display: 'flex', alignItems: 'center', gap: 12, padding: '8px 6px' }}
            >
              <Skeleton circle width={44} height={44} />
              <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 6 }}>
                <Skeleton width="32%" height={12} />
                <Skeleton width="56%" height={10} />
              </div>
            </div>
          ))}
        </div>
      )}
      {view?.loaded && (
        <>
          {young && (
            <div
              style={{
                marginBottom: 12,
                display: 'flex',
                alignItems: 'center',
                gap: 12,
                borderRadius: 10,
                background: 'var(--set-well)',
                padding: '10px 12px',
              }}
            >
              <HistoryRing size={30} stroke={2} tone="wait" progress={young.progress_milli / 1000}>
                <LockIcon size={11} />
              </HistoryRing>
              <p style={{ margin: 0, fontSize: 12, color: 'rgb(var(--ink) / 0.6)' }}>
                {t('chDevListYoung', { span: formatSpanParts(t, young.parts) })}
              </p>
            </div>
          )}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
            {view.devices.map((row) => (
              <DeviceRow
                key={row.device.id}
                row={row}
                young={young}
                busy={view.busy_device === row.device.id ? view.busy_kind : null}
                locked={locked}
                onRun={run}
              />
            ))}
          </div>
          {view.action_error && (
            <p className="ch-card__err" style={{ marginTop: 10 }}>
              {t(deviceErrorKey(view.action_error))}
            </p>
          )}
        </>
      )}
    </SettingsCard>
  );
});
