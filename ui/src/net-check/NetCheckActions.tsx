import { memo, useEffect, useState } from 'react';
import { rpc, useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { CheckIcon, CopyIcon, RefreshIcon, SendIcon } from '../ui';
import { ReportButton } from './ReportButton';

const DISCORD_URL = 'https://discord.gg/scnative';
const COPIED_RESET_MS = 1800;

export const NetCheckActions = memo(function NetCheckActions() {
  const t = useT();
  const lang = useLang();
  const running = useSlice('ui.netcheck', (s) => s?.running ?? false);
  const hasReport = useSlice('ui.netcheck', (s) => s?.hasReport ?? false);
  const worthSending = useSlice('ui.netcheck', (s) => s?.worthSending ?? false);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return undefined;
    const timer = window.setTimeout(() => setCopied(false), COPIED_RESET_MS);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const copyReport = () => {
    void rpc('netcheck.report_text', { lang })
      .then((text) => navigator.clipboard?.writeText(text))
      .then(() => setCopied(true))
      .catch(() => {});
  };

  const idle = !running && hasReport;

  return (
    <div className="nc-actions">
      {hasReport ? (
        <ReportButton trigger="netcheck" primary={worthSending} discordAfter />
      ) : (
        <button
          type="button"
          onClick={() => void rpc('opener.open_url', { url: DISCORD_URL }).catch(() => {})}
          disabled={running}
          className="hs-btn-sec"
        >
          <SendIcon size={13} />
          {t('ncSend')}
        </button>
      )}
      <div className="nc-actions__grid">
        <button type="button" onClick={copyReport} disabled={!idle} className="hs-btn-sec">
          {copied ? <CheckIcon size={13} /> : <CopyIcon size={13} />}
          {t('ncCopy')}
        </button>
        <button
          type="button"
          onClick={() => void rpc('ui.netcheck_run').catch(() => {})}
          disabled={running}
          className="hs-btn-sec"
        >
          <span className={running ? 'kc-spin' : undefined}>
            <RefreshIcon size={12} />
          </span>
          {t('ncAgain')}
        </button>
      </div>
    </div>
  );
});
