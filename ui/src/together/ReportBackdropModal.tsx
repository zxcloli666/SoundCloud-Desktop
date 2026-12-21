import { memo, useCallback, useState } from 'react';
import { RpcFailure, rpc, useSlice } from '../core';
import type { ReportReason } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  Button,
  CircleCheckIcon,
  EllipsisIcon,
  EyeIcon,
  EyeOffIcon,
  FlagIcon,
  Modal,
  RadioIcon,
  ShieldAlertIcon,
  TriangleAlertIcon,
} from '../ui';
import './together-backdrop.css';
import './together-report.css';

const COMMENT_MAX = 500;

const REASONS: ReadonlyArray<{ value: ReportReason; label: MessageKey }> = [
  { value: 'spam', label: 'tgBgReasonSpam' },
  { value: 'harassment', label: 'tgBgReasonHarassment' },
  { value: 'doxxing', label: 'tgBgReasonDoxxing' },
  { value: 'illegal', label: 'tgBgReasonIllegal' },
  { value: 'other', label: 'tgBgReasonOther' },
];

type Phase = 'edit' | 'sending' | 'sent' | 'changed' | 'failed';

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

export const ReportBackdropModal = memo(function ReportBackdropModal() {
  const t = useT();
  const open = useSlice('ui.together_backdrop', (s) => s?.report_open ?? false);
  const mediaId = useSlice('ui.together_backdrop', (s) => s?.media_id ?? null);
  const convId = useSlice('ui.together_backdrop', (s) => s?.conversation_id ?? null);
  const hidden = useSlice('ui.together_backdrop', (s) => s?.hidden ?? false);

  const [reason, setReason] = useState<ReportReason | null>(null);
  const [comment, setComment] = useState('');
  const [phase, setPhase] = useState<Phase>('edit');
  const [errMsg, setErrMsg] = useState<string | null>(null);

  const close = useCallback(() => {
    setReason(null);
    setComment('');
    setPhase('edit');
    setErrMsg(null);
    void rpc('ui.together_set_report_open', { open: false }).catch(() => {});
  }, []);

  const send = useCallback(async () => {
    if (!reason || !mediaId) return;
    setPhase('sending');
    setErrMsg(null);
    try {
      await rpc('rooms.backdrop_report', {
        media_id: mediaId,
        reason,
        comment: comment.trim() || null,
      });
      setPhase('sent');
    } catch (error: unknown) {
      if (error instanceof RpcFailure && error.code === 'media_missing') {
        setPhase('changed');
        return;
      }
      setErrMsg(
        error instanceof RpcFailure && error.message ? error.message : t('tgBgReportFailed'),
      );
      setPhase('failed');
    }
  }, [comment, mediaId, reason, t]);

  if (!open || !mediaId) return null;

  return (
    <Modal open={open} bare width={440} closeLabel={t('tgBgCancel')} onClose={close}>
      {phase === 'sent' || phase === 'changed' ? (
        <div className="tgb-done">
          <span className="tgb-done__ico">
            <CircleCheckIcon size={22} />
          </span>
          <h2 className="tgb__title">
            {t(phase === 'sent' ? 'tgBgReportSent' : 'tgBgReportChanged')}
          </h2>
          <div className="tgb-done__acts">
            {phase === 'sent' && !hidden && convId && (
              <Button
                variant="default"
                size="md"
                icon={<EyeOffIcon size={14} />}
                onClick={() => {
                  void rpc('chat.backdrop_hide', { conv: convId, hidden: true }).catch(() => {});
                  close();
                }}
              >
                {t('tgBgHide')}
              </Button>
            )}
            <Button variant="primary" size="md" onClick={close}>
              {t('tgBgDone')}
            </Button>
          </div>
        </div>
      ) : (
        <div className="tgb-report">
          <div className="tgb-report__head">
            <span className="tgb-report__ico">
              <FlagIcon size={16} />
            </span>
            <h2 className="tgb__title">{t('tgBgReportTitle')}</h2>
          </div>

          <div role="radiogroup" aria-label={t('tgBgReportTitle')} className="tgb-reasons">
            {REASONS.map((item) => {
              const active = reason === item.value;
              return (
                <button
                  key={item.value}
                  type="button"
                  role="radio"
                  aria-checked={active}
                  onClick={() => setReason(item.value)}
                  className={active ? 'tgb-reason is-active' : 'tgb-reason'}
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
            placeholder={t('tgBgReportComment')}
            aria-label={t('tgBgReportComment')}
            onChange={(e) => setComment(e.target.value)}
            className="tgb-comment"
          />

          {phase === 'failed' && errMsg && (
            <p role="alert" className="tgb-err">
              <TriangleAlertIcon size={14} />
              <span>{errMsg}</span>
            </p>
          )}

          <div className="tgb-report__acts">
            <Button variant="default" size="md" onClick={close}>
              {t('tgBgCancel')}
            </Button>
            <Button
              variant="warn"
              size="md"
              disabled={!reason || phase === 'sending'}
              onClick={() => void send()}
            >
              {t(phase === 'failed' ? 'tgBgRetry' : 'tgBgReportSend')}
            </Button>
          </div>
        </div>
      )}
    </Modal>
  );
});
