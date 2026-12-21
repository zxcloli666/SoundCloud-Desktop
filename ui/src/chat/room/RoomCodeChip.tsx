import { memo, useCallback, useEffect, useState } from 'react';
import { useSlice } from '../../core';
import { useT } from '../../i18n';
import { CheckIcon, CopyIcon } from '../../ui';

const COPIED_MS = 1600;

export const RoomCodeChip = memo(function RoomCodeChip() {
  const t = useT();
  const code = useSlice('ui.chat_room_header', (h) => h?.code ?? '');
  const inviteText = useSlice('ui.chat_room_header', (h) => h?.invite_text ?? '');
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), COPIED_MS);
    return () => window.clearTimeout(timer);
  }, [copied]);

  const copy = useCallback(() => {
    const text = inviteText || code;
    if (!text) return;
    void navigator.clipboard
      .writeText(text)
      .then(() => setCopied(true))
      .catch(() => {});
  }, [code, inviteText]);

  if (!code) return null;

  const label = t(copied ? 'chRmCopied' : 'chRmCopyInvite');
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={copy}
      className={copied ? 'ch-rm-code is-copied' : 'ch-rm-code'}
    >
      <span className="ch-rm-code__val">{code}</span>
      {copied ? (
        <CheckIcon size={12} />
      ) : (
        <span className="ch-rm-code__ico">
          <CopyIcon size={12} />
        </span>
      )}
    </button>
  );
});
