import { memo, type ReactNode, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { SleepKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  Button,
  CloseIcon,
  formatCountdown,
  IconButton,
  Meter,
  type MeterTone,
  MoonIcon,
  UploadIcon,
} from '../ui';
import './MenuActivityRows.css';

export function ActivityBar({
  ui,
  icon,
  title,
  valueText,
  ratio,
  indeterminate,
  tone = 'info',
  onClick,
  onCancel,
  onRetry,
  cancelLabel,
  retryLabel,
}: {
  ui: string;
  icon: ReactNode;
  title: string;
  valueText?: string;
  ratio?: number;
  indeterminate?: boolean;
  tone?: MeterTone;
  onClick?: () => void;
  onCancel?: () => void;
  onRetry?: () => void;
  cancelLabel?: string;
  retryLabel?: string;
}) {
  return (
    <div
      className={onClick ? 'tm-metric is-clickable' : 'tm-metric'}
      data-ui={ui}
      onClick={onClick}
    >
      <div className="tm-metric-head">
        <span className="tm-metric-name">
          {icon}
          <span className="tm-truncate">{title}</span>
        </span>
        <span className="tm-metric-actions">
          {onRetry && retryLabel ? (
            <Button
              variant="warn"
              size="xs"
              pill
              onClick={(event) => {
                event.stopPropagation();
                onRetry();
              }}
            >
              {retryLabel}
            </Button>
          ) : (
            valueText && <span className="tm-metric-val">{valueText}</span>
          )}
          {onCancel && cancelLabel && (
            <IconButton
              variant="subtle"
              size="xs"
              round
              aria-label={cancelLabel}
              icon={<CloseIcon size={9} />}
              onClick={(event) => {
                event.stopPropagation();
                onCancel();
              }}
            />
          )}
        </span>
      </div>
      <Meter value={ratio} indeterminate={indeterminate} tone={tone} label={title} />
    </div>
  );
}

export const MenuUploadBar = memo(function MenuUploadBar({ id }: { id: string }) {
  const t = useT();
  const upload = useSlice(`upload:${id}`, (u) => u);
  if (!upload || upload.phase === 'done' || upload.phase === 'cancelled') return null;
  const failed = upload.phase === 'failed';
  const ratio = upload.total > 0 ? upload.sent / upload.total : 0;
  const label = upload.title || t('activityUpload');

  return (
    <ActivityBar
      ui="tray-menu-upload"
      icon={<UploadIcon size={13} />}
      title={label}
      valueText={upload.total > 0 ? `${Math.round(ratio * 100)}%` : undefined}
      ratio={failed ? 1 : ratio}
      indeterminate={!failed && upload.total <= 0}
      tone={failed ? 'danger' : 'info'}
      onRetry={failed ? () => void rpc('library.upload_retry', { id }).catch(() => {}) : undefined}
      retryLabel={t('retry')}
      onCancel={() => void rpc('library.upload_cancel', { id }).catch(() => {})}
      cancelLabel={t('cancel')}
    />
  );
});

export const MenuSleepRow = memo(function MenuSleepRow({
  kind,
  endsAt,
}: {
  kind: SleepKind;
  endsAt: number | null;
}) {
  const t = useT();
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    if (kind !== 'time' || endsAt === null) return;
    setNow(Date.now());
    const id = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(id);
  }, [kind, endsAt]);

  const text =
    kind === 'track'
      ? t('sleepEndOfTrack')
      : endsAt !== null
        ? formatCountdown(Math.max(0, endsAt - now))
        : '';

  return (
    <div className="tm-chip-row" data-ui="tray-menu-sleep">
      <span className="tm-chip-left">
        <span className="tm-chip-icon">
          <MoonIcon size={13} />
        </span>
        <span className="tm-truncate">{t('activitySleep')}</span>
      </span>
      <span className="tm-chip-right">
        <span>{text}</span>
        <IconButton
          variant="subtle"
          size="xs"
          round
          aria-label={t('cancel')}
          icon={<CloseIcon size={9} />}
          onClick={() => void rpc('sleep.cancel').catch(() => {})}
        />
      </span>
    </div>
  );
});

export const MenuRoomRow = memo(function MenuRoomRow({
  title,
  onlineCount,
  onOpen,
}: {
  title: string;
  onlineCount: number;
  onOpen: () => void;
}) {
  const t = useT();
  return (
    <div className="tm-chip-row is-clickable" data-ui="tray-menu-room" onClick={onOpen}>
      <span className="tm-chip-left">
        <span className="tm-live-dot" aria-hidden="true" />
        <span className="tm-truncate">{title || t('activityRoom')}</span>
      </span>
      <span className="tm-chip-right">
        <span>{onlineCount}</span>
        <IconButton
          variant="subtle"
          size="xs"
          round
          aria-label={t('leave')}
          icon={<CloseIcon size={9} />}
          onClick={(event) => {
            event.stopPropagation();
            void rpc('rooms.leave').catch(() => {});
          }}
        />
      </span>
    </div>
  );
});
