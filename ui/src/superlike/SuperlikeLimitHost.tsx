import { memo, useCallback } from 'react';
import { rpc, useCapabilities, useSlice } from '../core';
import type { Language } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { openStar } from '../star';
import { Modal, StarIcon, SuperHeart, usePerfGates } from '../ui';
import { SlotPicker } from './SlotPicker';
import './SuperlikeLimitHost.css';

const pluralCache = new Map<string, Intl.PluralRules>();

function bodyKey(lang: Language, count: number): MessageKey {
  let pr = pluralCache.get(lang);
  if (!pr) {
    pr = new Intl.PluralRules(lang);
    pluralCache.set(lang, pr);
  }
  const form = pr.select(count);
  if (form === 'one') return 'libSuperLimitBodyOne';
  if (form === 'few') return 'libSuperLimitBodyFew';
  return 'libSuperLimitBodyOther';
}

export const SuperlikeLimitHost = memo(function SuperlikeLimitHost() {
  const t = useT();
  const caps = useCapabilities();
  const lang = useLang();
  const perf = usePerfGates();
  const view = useSlice('ui.superlike_limit', (v) => v);

  const onClose = useCallback(() => {
    void rpc('ui.superlike_limit_close').catch(() => {});
  }, []);

  const onOpenStar = useCallback(() => {
    void rpc('ui.superlike_limit_close').catch(() => {});
    openStar({ intent: 'buy' });
  }, []);

  const onPick = useCallback((fromUrn: string) => {
    void rpc('ui.superlike_limit_pick', { from_urn: fromUrn }).catch(() => {});
  }, []);

  if (!view?.open) return null;

  const titleParts = t('libSuperLimitTitle').split('<star/>');
  const titleBefore = titleParts[0] ?? '';
  const titleAfter = titleParts[1] ?? '';

  return (
    <Modal open={view.open} onClose={onClose} closeLabel={t('close')} width={460}>
      <div className="sl-limit" data-ui="superlike-limit">
        {perf.glow && <span aria-hidden="true" className="sl-limit__bloom" />}
        <div className="sl-limit__head">
          <SuperHeart size={52} />
          <h2 className="sl-limit__title">
            {titleBefore}
            {caps.payments && (
              <button type="button" onClick={onOpenStar} className="sl-limit__star-badge">
                <StarIcon size={12} filled />
                <span>{t('star')}</span>
              </button>
            )}
            {titleAfter}
          </h2>
          {view.limit > 0 && (
            <p className="sl-limit__body">{t(bodyKey(lang, view.limit), { count: view.limit })}</p>
          )}
          {caps.payments && (
            <button type="button" onClick={onOpenStar} className="sl-limit__cta">
              <StarIcon size={16} filled />
              <span>{t('libSuperGetStar')}</span>
            </button>
          )}
        </div>

        <SlotPicker
          slots={view.slots}
          toFree={view.to_free}
          loading={view.loading}
          busyUrn={view.busy_urn ?? null}
          onPick={onPick}
        />
      </div>
    </Modal>
  );
});
