import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../core';
import type { SleepKind } from '../core/gen/rpc';
import { useT } from '../i18n';
import {
  Button,
  CloseIcon,
  IconButton,
  Meter,
  type MeterTone,
  MoonIcon,
  UploadIcon,
  UsersIcon,
} from '../ui';

export type JobItem = {
  key: string;
  icon: ReactNode;
  title: string;
  badge?: string;
  sub?: string;
  failedText?: string;
  skippedText?: string;
  value?: string;
  ratio?: number;
  indeterminate?: boolean;
  tone?: MeterTone;
  onOpen?: () => void;
  onCancel?: () => void;
  onRetry?: () => void;
};

export function JobCard({
  icon,
  title,
  badge,
  sub,
  failedText,
  skippedText,
  value,
  ratio,
  indeterminate,
  tone = 'info',
  onOpen,
  onCancel,
  onRetry,
  retryLabel,
  cancelLabel,
}: Omit<JobItem, 'key'> & { retryLabel: string; cancelLabel: string }) {
  return (
    <div className={onOpen ? 'sh-act-job is-clickable' : 'sh-act-job'} onClick={onOpen}>
      <div className="sh-act-job__head">
        <span className="sh-act-job__name">
          {icon}
          <span className="sh-act-job__title">{title}</span>
          {badge && <span className="sh-act-job__badge">{badge}</span>}
        </span>
        <span className="sh-act-job__meta">
          {onRetry ? (
            <Button
              variant="warn"
              size="xs"
              pill
              onClick={(e) => {
                e.stopPropagation();
                onRetry();
              }}
            >
              {retryLabel}
            </Button>
          ) : (
            value && <span className="sh-act-job__val">{value}</span>
          )}
          {onCancel && (
            <IconButton
              variant="subtle"
              size="xs"
              round
              aria-label={cancelLabel}
              icon={<CloseIcon size={9} />}
              onClick={(e) => {
                e.stopPropagation();
                onCancel();
              }}
            />
          )}
        </span>
      </div>
      {sub && <div className="sh-act-job__sub">{sub}</div>}
      {failedText && <div className="sh-act-job__fail">{failedText}</div>}
      {skippedText && <div className="sh-act-job__skip">{skippedText}</div>}
      <Meter value={ratio} indeterminate={indeterminate} tone={tone} size="sm" label={title} />
    </div>
  );
}

export const UploadJobRow = memo(function UploadJobRow({
  id,
  onClose,
}: {
  id: string;
  onClose?: () => void;
}) {
  const t = useT();
  const up = useSlice(`upload:${id}`, (u) => u);
  if (!up || up.phase === 'done' || up.phase === 'cancelled') return null;
  const failed = up.phase === 'failed';
  const ratio = up.total > 0 ? up.sent / up.total : 0;
  return (
    <JobCard
      icon={<UploadIcon size={13} />}
      title={up.title || t('activityUpload')}
      value={up.total > 0 ? `${Math.round(ratio * 100)}%` : undefined}
      ratio={failed ? 1 : ratio}
      indeterminate={!failed && up.total <= 0}
      tone={failed ? 'danger' : 'info'}
      onOpen={() => {
        onClose?.();
        void rpc('ui.set_upload_open', { open: true }).catch(() => {});
      }}
      onRetry={failed ? () => void rpc('library.upload_retry', { id }).catch(() => {}) : undefined}
      onCancel={() => void rpc('library.upload_cancel', { id }).catch(() => {})}
      retryLabel={t('retry')}
      cancelLabel={t('cancel')}
    />
  );
});

export function ActivityPopoverBody({
  jobs,
  firstUpload,
  room,
  sleep,
  onClose,
}: {
  jobs: readonly JobItem[];
  firstUpload: string | null;
  room: { title: string; onlineCount: number } | null;
  sleep: { kind: SleepKind; endsAt: number | null } | null;
  onClose: () => void;
}) {
  const t = useT();
  return (
    <div className="sh-act-pop">
      <div className="sh-act-pop__head">{t('activity')}</div>
      {jobs.map(({ key, ...rest }) => (
        <JobCard key={key} {...rest} retryLabel={t('retry')} cancelLabel={t('cancel')} />
      ))}
      {firstUpload && <UploadJobRow id={firstUpload} onClose={onClose} />}
      {room && (
        <div
          className="sh-act-chip is-clickable"
          onClick={() => {
            onClose();
            void rpc('ui.together_set_open', { open: true, view: 'live' }).catch(() => {});
          }}
        >
          <span className="sh-act-chip__l">
            <UsersIcon size={13} />
            <span>{room.title || t('activityRoom')}</span>
          </span>
          <span className="sh-act-chip__r">
            <span>{room.onlineCount}</span>
            <IconButton
              variant="subtle"
              size="xs"
              round
              aria-label={t('leave')}
              icon={<CloseIcon size={9} />}
              onClick={(e) => {
                e.stopPropagation();
                void rpc('rooms.leave').catch(() => {});
              }}
            />
          </span>
        </div>
      )}
      {sleep && (
        <div className="sh-act-chip">
          <span className="sh-act-chip__l">
            <MoonIcon size={13} />
            <span>{t('activitySleep')}</span>
          </span>
          <span className="sh-act-chip__r">
            <span>{sleep.kind === 'track' ? t('sleepEndOfTrack') : '...'}</span>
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
      )}
    </div>
  );
}
