import { memo } from 'react';
import { rpc } from '../core';
import { useLang, useT } from '../i18n';
import { OpenExternalIcon } from '../ui';
import { helpUrl } from './scope';

export const HelpLink = memo(function HelpLink({ compact = false }: { compact?: boolean }) {
  const t = useT();
  const lang = useLang();
  const open = () =>
    void rpc('opener.open_url', { url: helpUrl('fix/sync', lang) }).catch(() => {});

  if (compact) {
    return (
      <button
        type="button"
        onClick={open}
        title={t('syncLearnMore')}
        aria-label={t('syncLearnMore')}
        className="sw-help-icon"
      >
        <OpenExternalIcon size={13} />
      </button>
    );
  }

  return (
    <button type="button" onClick={open} className="sw-help-link">
      <OpenExternalIcon size={12} />
      <span>{t('syncLearnMore')}</span>
    </button>
  );
});
