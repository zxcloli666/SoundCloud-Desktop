import { memo, useEffect, useState } from 'react';
import { rpc } from '../core';
import { useT } from '../i18n';
import { CheckIcon, CopyIcon, OpenExternalIcon } from '../ui';

const COPIED_RESET_MS = 1800;

export const CopyLine = memo(function CopyLine({
  text,
  action = 'copy',
  label,
  step,
}: {
  text: string;
  action?: 'copy' | 'open';
  label?: string;
  step?: number;
}) {
  const t = useT();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return undefined;
    const timer = window.setTimeout(() => setCopied(false), COPIED_RESET_MS);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const run = () => {
    if (action === 'open') {
      void rpc('opener.open_url', { url: text }).catch(() => {});
      return;
    }
    void navigator.clipboard
      ?.writeText(text)
      .then(() => setCopied(true))
      .catch(() => {});
  };

  const hint = t(action === 'open' ? 'ncManualOpen' : 'ncManualCopy');

  return (
    <div className="nc-copy">
      {step !== undefined && <span className="nc-copy__step">{step}</span>}
      {label ? (
        <span className="nc-copy__text">{label}</span>
      ) : (
        <code className="nc-copy__text nc-copy__text--mono" title={text}>
          {text}
        </code>
      )}
      <button
        type="button"
        onClick={run}
        aria-label={hint}
        title={hint}
        className={copied ? 'nc-copy__btn is-ok' : 'nc-copy__btn'}
      >
        {action === 'open' ? (
          <OpenExternalIcon size={14} />
        ) : copied ? (
          <CheckIcon size={14} />
        ) : (
          <CopyIcon size={14} />
        )}
      </button>
    </div>
  );
});
