import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import { useT } from '../../i18n';
import { SendIcon } from '../../ui';

export const ShareButton = memo(function ShareButton({
  kind,
  urn,
  className = '',
  compact = false,
}: {
  kind: 'track' | 'playlist' | 'user';
  urn: string;
  className?: string;
  compact?: boolean;
}) {
  const t = useT();
  const shown = useSlice('ui.chat_shell', (s) => s?.shown ?? false);
  if (!shown || !urn) return null;

  const open = () => {
    if (kind === 'track') {
      void rpc('ui.chat_share_open_track', { urn }).catch(() => {});
    } else if (kind === 'playlist') {
      void rpc('ui.chat_share_open_playlist', { urn }).catch(() => {});
    } else {
      void rpc('ui.chat_share_open_user', { urn }).catch(() => {});
    }
  };

  return (
    <button
      type="button"
      data-ui="chat-share-btn"
      title={t('chShareAction')}
      aria-label={t('chShareAction')}
      onClick={open}
      className={compact ? `ch-share-btn is-compact ${className}` : `ch-share-btn ${className}`}
    >
      <SendIcon size={compact ? 14 : 15} />
      {!compact && <span>{t('chShareAction')}</span>}
    </button>
  );
});
