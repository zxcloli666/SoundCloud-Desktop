import { memo, useCallback } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import type { ChatAlertActionKind, ChatDeviceAlertView } from '../core/gen/rpc';
import { useLang, useT } from '../i18n';
import { Button, CircleCheckIcon, LoaderIcon, Modal, ShieldAlertIcon } from '../ui';
import { DeviceFacts, DeviceGlyph } from './DeviceGlyph';
import { deviceErrorKey, formatRelativeTime, formatSpanParts } from './format';

const DeviceAlertBody = memo(function DeviceAlertBody({
  alert,
  onAct,
}: {
  alert: ChatDeviceAlertView;
  onAct: (kind: ChatAlertActionKind) => void;
}) {
  const t = useT();
  const lang = useLang();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const { device, queued, waiting, progress_milli, added, countdown, busy, outcome, error } = alert;

  const ringOutcome = outcome === 'confirmed' ? 'open' : outcome === 'revoked' ? 'closed' : null;
  const pulse = visible && perf === 'beauty' && outcome === null;

  return (
    <div data-ui="chat-device-alert" className="ch-alert-modal">
      {queued > 1 && (
        <span className="ch-alert-modal__queue">{t('chDevAlertQueue', { count: queued - 1 })}</span>
      )}
      <div style={{ position: 'relative' }}>
        {pulse && (
          <span
            aria-hidden="true"
            style={{
              position: 'absolute',
              inset: 0,
              borderRadius: 999,
              border: '1px solid rgb(var(--ink) / 0.25)',
              animation: 'chat-device-arrive 1.6s var(--ease-apple) 2 both',
              pointerEvents: 'none',
            }}
          />
        )}
        <DeviceGlyph
          device={device}
          waiting={waiting}
          progress={progress_milli / 1000}
          size={104}
          stroke={3}
          outcome={ringOutcome}
        />
      </div>
      <h2
        style={{
          margin: '20px 0 0',
          fontSize: 19,
          fontWeight: 700,
          color: 'rgb(var(--ink) / 0.92)',
        }}
      >
        {device.name}
      </h2>
      <p className="ch-card__sub" style={{ marginTop: 4 }}>
        {t('chDevAlertTitle')}
      </p>
      <div style={{ marginTop: 12 }}>
        <DeviceFacts device={device} time={formatRelativeTime(t, lang, added)} centered />
      </div>

      {outcome === 'confirmed' ? (
        <p style={{ marginTop: 16, fontSize: 12.5, fontWeight: 600, color: 'rgb(var(--ok))' }}>
          {t('chDevAlertUnlocked')}
        </p>
      ) : outcome === 'revoked' ? (
        <div style={{ marginTop: 16, display: 'flex', flexDirection: 'column', gap: 4 }}>
          <p style={{ margin: 0, fontSize: 12.5, fontWeight: 600, color: 'rgb(var(--bad))' }}>
            {t('chDevAlertRevoked')}
          </p>
          <p className="ch-card__hint">{t('chDevAlertRevokedHint')}</p>
        </div>
      ) : countdown && !countdown.expired ? (
        <p
          style={{
            marginTop: 16,
            display: 'inline-flex',
            alignItems: 'center',
            gap: 8,
            fontSize: 12,
            color: 'rgb(var(--ink) / 0.52)',
          }}
        >
          <span
            aria-hidden="true"
            style={{ width: 6, height: 6, borderRadius: 999, background: 'var(--color-accent)' }}
          />
          {t('chDevAlertOpensIn', { span: formatSpanParts(t, countdown.parts) })}
        </p>
      ) : null}

      {outcome === 'revoked' ? (
        <div className="ch-alert-modal__grid ch-alert-modal__grid--one">
          <Button variant="default" size="md" onClick={() => onAct('dismiss_done')}>
            {t('chDevAlertDone')}
          </Button>
        </div>
      ) : (
        <div
          className={
            device.actions.not_me
              ? 'ch-alert-modal__grid'
              : 'ch-alert-modal__grid ch-alert-modal__grid--one'
          }
        >
          <Button
            variant="primary"
            size="md"
            disabled={outcome !== null || busy !== null}
            icon={busy === 'confirm' ? <LoaderIcon size={15} /> : <CircleCheckIcon size={15} />}
            onClick={() => onAct('confirm')}
          >
            {t('chDevAlertConfirm')}
          </Button>
          {device.actions.not_me && (
            <Button
              variant="danger"
              size="md"
              disabled={outcome !== null || busy !== null}
              icon={busy === 'not_me' ? <LoaderIcon size={15} /> : <ShieldAlertIcon size={15} />}
              onClick={() => onAct('not_me')}
            >
              {t('chDevAlertNotMe')}
            </Button>
          )}
        </div>
      )}
      {error && (
        <p className="ch-card__err" style={{ marginTop: 12 }}>
          {t(deviceErrorKey(error))}
        </p>
      )}
    </div>
  );
});

export const DeviceAlertHost = memo(function DeviceAlertHost() {
  const t = useT();
  const alert = useSlice('ui.chat_devices', (d) => d?.alert ?? null);
  const alertId = alert?.device.id ?? null;

  const act = useCallback(
    (kind: ChatAlertActionKind) => {
      if (!alertId) return;
      void rpc('ui.chat_alert_act', { id: alertId, kind }).catch(() => {});
    },
    [alertId],
  );

  return (
    <Modal
      open={alert !== null}
      bare
      width={380}
      zIndex={95}
      closeLabel={t('chDevAlertDone')}
      onClose={() => act('dismiss_later')}
    >
      {alert && <DeviceAlertBody key={alert.device.id} alert={alert} onAct={act} />}
    </Modal>
  );
});
