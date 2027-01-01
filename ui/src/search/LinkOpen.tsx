import { memo, useEffect } from 'react';
import { rpc, useSlice } from '../core';
import type { LinkFailure } from '../core/gen/rpc';
import { type MessageKey, useT } from '../i18n';
import { navigate } from '../router';
import { AlertCircleIcon, ArrowLeftIcon, Button, LinkIcon, RefreshIcon } from '../ui';
import './LinkOpen.css';

const TITLE_KEY: Record<LinkFailure, MessageKey> = {
  not_found: 'searchLinkNotFoundTitle',
  unsupported: 'searchLinkUnsupportedTitle',
  unreachable: 'searchLinkUnreachableTitle',
};

const BODY_KEY: Partial<Record<LinkFailure, MessageKey>> = {
  not_found: 'searchLinkNotFoundBody',
  unreachable: 'searchLinkUnreachableBody',
};

export const LinkOpen = memo(function LinkOpen() {
  const t = useT();
  const link = useSlice('ui.search_header', (s) => s?.link ?? null);

  useEffect(() => {
    if (link?.status !== 'resolved' || !link.route) return;
    navigate(link.route);
    void rpc('ui.search_clear_link').catch(() => {});
  }, [link?.status, link?.route]);

  if (!link) return null;
  const failed = link.status === 'failed';
  const failure = link.failure ?? 'unreachable';
  const bodyKey = failed ? BODY_KEY[failure] : undefined;

  return (
    <div className="sr-link-wrap">
      <div className="sr-link-card" data-ui="glass-card">
        <div className="sr-link-card__icon">
          {failed ? <AlertCircleIcon size={24} /> : <span className="sr-link-card__spin" />}
        </div>
        <div className="sr-link-card__copy">
          <p className="sr-link-card__title">
            {failed ? t(TITLE_KEY[failure]) : t('searchLinkOpening')}
          </p>
          {bodyKey && <p className="sr-link-card__body">{t(bodyKey)}</p>}
          <p className="sr-link-card__url">
            <LinkIcon size={12} />
            <span>{link.display}</span>
          </p>
        </div>
        <div className="sr-link-card__acts">
          <Button
            variant="ghost"
            size="md"
            icon={<ArrowLeftIcon size={14} />}
            data-ui="back"
            onClick={() => void rpc('ui.search_clear_link').catch(() => {})}
          >
            {t('back')}
          </Button>
          {failed && failure === 'unreachable' && (
            <Button
              variant="default"
              size="md"
              icon={<RefreshIcon size={14} />}
              onClick={() => void rpc('ui.search_retry', { scope: 'link' }).catch(() => {})}
            >
              {t('retry')}
            </Button>
          )}
        </div>
      </div>
    </div>
  );
});
