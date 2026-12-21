import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ChatReportTargetView, ReportReason } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import {
  BanIcon,
  Button,
  CheckIcon,
  EllipsisIcon,
  FlagIcon,
  IdCardIcon,
  LockIcon,
  MegaphoneIcon,
  Modal,
  ShieldAlertIcon,
  Switch,
  TimerIcon,
  TrashIcon,
  TriangleAlertIcon,
} from '../ui';
import { chatErrorKey } from './format';

const COMMENT_MAX = 500;

const REASONS: ReadonlyArray<{ id: ReportReason; key: MessageKey }> = [
  { id: 'spam', key: 'chRepSpam' },
  { id: 'harassment', key: 'chRepHarassment' },
  { id: 'doxxing', key: 'chRepDoxxing' },
  { id: 'illegal', key: 'chRepIllegal' },
  { id: 'other', key: 'chRepOther' },
];

const FORBIDDEN: ReadonlyArray<{ id: ReportReason; key: MessageKey }> = [
  { id: 'spam', key: 'chSetPolicySpam' },
  { id: 'harassment', key: 'chSetPolicyHarassment' },
  { id: 'doxxing', key: 'chSetPolicyDoxxing' },
  { id: 'illegal', key: 'chSetPolicyIllegal' },
];

function reasonIcon(id: ReportReason, size = 14) {
  switch (id) {
    case 'spam':
      return <MegaphoneIcon size={size} />;
    case 'harassment':
      return <ShieldAlertIcon size={size} />;
    case 'doxxing':
      return <IdCardIcon size={size} />;
    case 'illegal':
      return <TriangleAlertIcon size={size} />;
    default:
      return <EllipsisIcon size={size} />;
  }
}

export const ForbiddenGrid = memo(function ForbiddenGrid() {
  const t = useT();
  return (
    <div className="ch-policy-grid">
      {FORBIDDEN.map((item) => (
        <div
          key={item.id}
          className={
            item.id === 'illegal' ? 'ch-policy-item ch-policy-item--full' : 'ch-policy-item'
          }
        >
          <span style={{ color: 'rgb(var(--bad))', display: 'inline-flex' }}>
            {reasonIcon(item.id, 14)}
          </span>
          <span>{t(item.key)}</span>
        </div>
      ))}
    </div>
  );
});

export const PolicyLadder = memo(function PolicyLadder() {
  const t = useT();
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <ol className="ch-policy-ladder">
        <li>
          <TrashIcon size={13} />
          <span>{t('chSetLadderDelete')}</span>
        </li>
        <li>
          <TimerIcon size={13} />
          <span>{t('chSetLadderRepeat')}</span>
        </li>
        <li>
          <BanIcon size={13} />
          <span>{t('chSetLadderIllegal')}</span>
        </li>
      </ol>
      <p style={{ margin: 0, fontSize: 11.5, color: 'rgb(var(--ok))' }}>{t('chSetPolicyKeeps')}</p>
    </div>
  );
});

export const PrivacyNote = memo(function PrivacyNote() {
  const t = useT();
  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 8,
        fontSize: 12,
        color: 'rgb(var(--ink) / 0.65)',
      }}
    >
      <p style={{ margin: 0, display: 'flex', alignItems: 'flex-start', gap: 8 }}>
        <span style={{ color: 'rgb(var(--ok))', display: 'inline-flex', marginTop: 1 }}>
          <LockIcon size={14} />
        </span>
        <span>{t('chSetPrivEncrypted')}</span>
      </p>
      <p style={{ margin: 0, display: 'flex', alignItems: 'flex-start', gap: 8 }}>
        <span style={{ color: 'rgb(var(--ink) / 0.45)', display: 'inline-flex', marginTop: 1 }}>
          <FlagIcon size={14} />
        </span>
        <span>{t('chSetPrivReports')}</span>
      </p>
    </div>
  );
});

const ReportBody = memo(function ReportBody({
  target,
  onClose,
}: {
  target: ChatReportTargetView;
  onClose: () => void;
}) {
  const t = useT();
  const [reason, setReason] = useState<ReportReason | null>(null);
  const [comment, setComment] = useState('');
  const [alsoBlock, setAlsoBlock] = useState(false);

  const send = () => {
    if (!reason || target.phase === 'sending') return;
    void rpc('ui.chat_report_submit', {
      conv: target.conv_id,
      reason,
      comment: comment.trim() || null,
      also_block: alsoBlock,
      user_id: target.user_id,
      seq_from: target.seq_from,
      seq_to: target.seq_to,
    }).catch(() => {});
  };

  if (target.phase === 'sent') {
    return (
      <div className="ch-del-stack" style={{ padding: '24px 0' }}>
        <div className="ch-card__ico ch-card__ico--ok">
          <CheckIcon size={22} />
        </div>
        <h3 className="ch-card__title">{t('chRepSent')}</h3>
      </div>
    );
  }

  return (
    <div className="ch-modal-body">
      <div className="ch-reasons">
        {REASONS.map((item) => (
          <button
            key={item.id}
            type="button"
            aria-pressed={reason === item.id}
            onClick={() => setReason(item.id)}
            className={item.id === 'other' ? 'ch-reason ch-reason--full' : 'ch-reason'}
          >
            {reasonIcon(item.id, 15)}
            <span>{t(item.key)}</span>
          </button>
        ))}
      </div>
      <textarea
        value={comment}
        maxLength={COMMENT_MAX}
        onChange={(event) => setComment(event.target.value)}
        placeholder={t('chRepComment')}
        rows={2}
        className="ch-textarea"
      />
      {target.user_id && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            borderRadius: 14,
            background: 'rgb(var(--ink) / 0.03)',
            padding: '10px 14px',
            fontSize: 12.5,
            fontWeight: 500,
          }}
        >
          <span>{t('chRepAlsoBlock')}</span>
          <Switch checked={alsoBlock} onChange={setAlsoBlock} label={t('chRepAlsoBlock')} />
        </div>
      )}
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          gap: 10,
          borderRadius: 14,
          border: '1px solid rgb(var(--ink) / 0.06)',
          background: 'rgb(var(--ink) / 0.02)',
          padding: 12,
        }}
      >
        <PolicyLadder />
        <PrivacyNote />
      </div>
      {target.error && <p className="ch-card__err">{t(chatErrorKey(target.error))}</p>}
      <div style={{ display: 'flex', gap: 8 }}>
        <Button variant="default" size="md" onClick={onClose} style={{ flex: 1 }}>
          {t('chCancel')}
        </Button>
        <Button
          variant="danger"
          size="md"
          disabled={!reason || target.phase === 'sending'}
          onClick={send}
          style={{ flex: 1 }}
        >
          {t('chRepSend')}
        </Button>
      </div>
    </div>
  );
});

export const ReportSheet = memo(function ReportSheet() {
  const t = useT();
  const target = useSlice('ui.chat_modals', (m) => m?.report_target ?? null);
  const close = () => void rpc('ui.chat_close_report').catch(() => {});

  return (
    <Modal
      open={target !== null}
      width={460}
      locked={target?.phase === 'sending'}
      icon={<FlagIcon size={16} />}
      title={target ? t('chRepTitle', { name: target.name.trim() || t('chUnknown') }) : ''}
      closeLabel={t('chCancel')}
      onClose={close}
    >
      {target && (
        <ReportBody key={`${target.conv_id}:${target.seq_to}`} target={target} onClose={close} />
      )}
    </Modal>
  );
});
