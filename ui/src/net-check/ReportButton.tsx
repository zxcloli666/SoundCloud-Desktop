import { memo, useState } from 'react';
import { APP_LINKS, rpc, useCapabilities } from '../core';
import type { DiagReportResult, DiagTrigger } from '../core/gen/rpc';
import { useT } from '../i18n';
import { CheckIcon, FolderIcon, LifeBuoyIcon, MessageCircleIcon, RefreshIcon } from '../ui';

type Phase = { name: 'idle' } | { name: 'sending' } | { name: 'done'; result: DiagReportResult };

export const ReportButton = memo(function ReportButton({
  trigger,
  primary,
  discordAfter = false,
}: {
  trigger: DiagTrigger;
  primary?: boolean;
  discordAfter?: boolean;
}) {
  const t = useT();
  const caps = useCapabilities();
  const [phase, setPhase] = useState<Phase>({ name: 'idle' });
  const btnClass = primary ? 'hs-btn-primary' : 'hs-btn-sec';

  const openDiscord = () => void rpc('opener.open_url', { url: APP_LINKS.discord }).catch(() => {});

  const send = () => {
    setPhase({ name: 'sending' });
    void rpc('diag.send_report', { trigger })
      .then((result) => {
        if (result.kind === 'code') {
          void navigator.clipboard?.writeText(result.code).catch(() => {});
          if (discordAfter) openDiscord();
        }
        setPhase({ name: 'done', result });
      })
      .catch(() => setPhase({ name: 'idle' }));
  };

  if (phase.name === 'done' && phase.result.kind === 'code') {
    return (
      <div className="nc-report-box">
        <div className="nc-report-code">
          <span className="nc-report-code__val">{phase.result.code}</span>
          <span className="nc-tone-ok">
            <CheckIcon size={20} />
          </span>
        </div>
        <button type="button" onClick={openDiscord} className={btnClass}>
          <MessageCircleIcon size={14} />
          {t('dgOpenDiscord')}
        </button>
      </div>
    );
  }

  if (phase.name === 'done' && phase.result.kind === 'file') {
    const file = phase.result.file;
    return (
      <div className="nc-report-box">
        <code className="nc-report-file">{file}</code>
        {caps.file_reveal && (
          <button
            type="button"
            onClick={() => void rpc('diag.reveal_report').catch(() => {})}
            className={btnClass}
          >
            <FolderIcon size={14} />
            {t('dgReveal')}
          </button>
        )}
        <p className="nc-report-note">{t('dgAttach')}</p>
      </div>
    );
  }

  const sending = phase.name === 'sending';
  return (
    <button type="button" onClick={send} disabled={sending} className={btnClass}>
      {sending ? (
        <span className="kc-spin">
          <RefreshIcon size={14} />
        </span>
      ) : (
        <LifeBuoyIcon size={14} />
      )}
      {t(sending ? 'dgSending' : 'dgSend')}
    </button>
  );
});
