import { memo, useState } from 'react';
import { rpc } from '../../core';
import type { ChatBackdropDialogView, ReportReason } from '../../core/gen/rpc';
import { type MessageKey, useT } from '../../i18n';
import {
  Button,
  CircleCheckIcon,
  EllipsisIcon,
  EyeIcon,
  EyeOffIcon,
  FlagIcon,
  RadioIcon,
  ShieldAlertIcon,
  TriangleAlertIcon,
} from '../../ui';

const COMMENT_MAX = 500;

const REASONS: ReadonlyArray<{ value: ReportReason; label: MessageKey }> = [
  { value: 'spam', label: 'chRepSpam' },
  { value: 'harassment', label: 'chRepHarassment' },
  { value: 'doxxing', label: 'chRepDoxxing' },
  { value: 'illegal', label: 'chRepIllegal' },
  { value: 'other', label: 'chRepOther' },
];

function ReasonIcon({ reason }: { reason: ReportReason }) {
  switch (reason) {
    case 'spam':
      return <RadioIcon size={15} />;
    case 'harassment':
      return <TriangleAlertIcon size={15} />;
    case 'doxxing':
      return <EyeIcon size={15} />;
    case 'illegal':
      return <ShieldAlertIcon size={15} />;
    case 'other':
      return <EllipsisIcon size={15} />;
  }
}

export const ReportBackdrop = memo(function ReportBackdrop({
  view,
  onClose,
}: {
  view: ChatBackdropDialogView;
  onClose: () => void;
}) {
  const t = useT();
  const [reason, setReason] = useState<ReportReason | null>(null);
  const [comment, setComment] = useState('');

  if (view.report_phase === 'sent' || view.report_phase === 'changed') {
    return (
      <div className="ch-bg-report-done">
        <span className="ch-bg-report-done__ico">
          <CircleCheckIcon size={22} />
        </span>
        <h2 className="ch-bg-picker__title">
          {t(view.report_phase === 'sent' ? 'chBgReportSent' : 'chBgReportChanged')}
        </h2>
        <div className="ch-bg-report-done__acts">
          {view.report_phase === 'sent' && !view.report_hidden && view.conversation_id && (
            <Button
              variant="default"
              size="md"
              icon={<EyeOffIcon size={14} />}
              onClick={() => {
                void rpc('ui.chat_backdrop_hide', {
                  conv: view.conversation_id!,
                  hidden: true,
                }).catch(() => {});
                onClose();
              }}
            >
              {t('chBgHide')}
            </Button>
          )}
          <Button variant="primary" size="md" onClick={onClose}>
            {t('chBgDone')}
          </Button>
        </div>
      </div>
    );
  }

  const errKey: MessageKey =
    view.report_error === 'request_limit'
      ? 'chBgErrorsRequestLimit'
      : view.report_error === 'offline'
        ? 'chBgErrorsOffline'
        : 'chBgReportFailed';

  const send = () => {
    if (!reason) return;
    void rpc('ui.chat_backdrop_report_send', {
      reason,
      comment: comment.trim() || null,
    }).catch(() => {});
  };

  return (
    <div className="ch-bg-report">
      <div className="ch-bg-report__head">
        <span className="ch-bg-report__ico">
          <FlagIcon size={16} />
        </span>
        <h2 className="ch-bg-picker__title">{t('chBgReportTitle')}</h2>
      </div>

      <div role="radiogroup" aria-label={t('chBgReportTitle')} className="ch-bg-reasons">
        {REASONS.map((item) => {
          const active = reason === item.value;
          return (
            <button
              key={item.value}
              type="button"
              role="radio"
              aria-checked={active}
              onClick={() => setReason(item.value)}
              className={active ? 'ch-bg-reason is-active' : 'ch-bg-reason'}
            >
              <ReasonIcon reason={item.value} />
              <span>{t(item.label)}</span>
            </button>
          );
        })}
      </div>

      <textarea
        value={comment}
        maxLength={COMMENT_MAX}
        rows={2}
        placeholder={t('chBgReportComment')}
        aria-label={t('chBgReportComment')}
        onChange={(e) => setComment(e.target.value)}
        className="ch-bg-comment"
      />

      {view.report_phase === 'failed' && (
        <p role="alert" className="ch-bg-report__err">
          <TriangleAlertIcon size={14} />
          <span>{t(errKey)}</span>
        </p>
      )}

      <div className="ch-bg-report__acts">
        <Button variant="default" size="md" onClick={onClose}>
          {t('chBgCancel')}
        </Button>
        <Button
          variant="warn"
          size="md"
          disabled={!reason || view.report_phase === 'sending'}
          onClick={send}
        >
          {t(view.report_phase === 'failed' ? 'chBgRetry' : 'chBgReportSend')}
        </Button>
      </div>
    </div>
  );
});
