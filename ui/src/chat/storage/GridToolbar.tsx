import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { MineOrder } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { CheckIcon, CloseIcon, formatBytes, TrashIcon } from '../../ui';
import { tPlural } from '../threadFormat';
import { shallowEq } from './storageUtils';

const ORDERS: readonly {
  id: MineOrder;
  key: 'chStoOrderNew' | 'chStoOrderOld' | 'chStoOrderBig';
}[] = [
  { id: 'new', key: 'chStoOrderNew' },
  { id: 'old', key: 'chStoOrderOld' },
  { id: 'big', key: 'chStoOrderBig' },
];

export const GridToolbar = memo(function GridToolbar() {
  const t = useT();
  const lang = useLang();
  const bar = useSlice(
    'ui.chat_storage_summary',
    (s) =>
      s
        ? {
            order: s.order,
            originId: s.origin?.id ?? null,
            originTitle: s.origin?.title ?? null,
            originGone: s.origin?.gone ?? false,
            selecting: s.selecting,
            selectedCount: s.selectedCount,
            selectedBytes: s.selectedBytes,
            allSelected: s.allSelected,
            hasItems: s.hasItems,
          }
        : null,
    shallowEq,
  );
  if (!bar) return null;

  const originName = bar.originId
    ? bar.originGone
      ? t('chStoChatsGoneChat')
      : bar.originTitle || t('chStoChatsSomeChat')
    : null;

  return (
    <ProfileScope id="chat-storage-toolbar">
      <div data-ui="chat-storage-toolbar" className="ch-sto-bar">
        <div className="ch-sto-bar__left">
          <div role="radiogroup" aria-label={t('chStoOrderLabel')} className="ch-sto-order">
            {ORDERS.map((opt) => (
              <button
                key={opt.id}
                type="button"
                role="radio"
                aria-checked={bar.order === opt.id}
                onClick={() => void rpc('ui.chat_storage_order', { order: opt.id }).catch(() => {})}
                className={
                  bar.order === opt.id ? 'ch-sto-order__btn is-active' : 'ch-sto-order__btn'
                }
              >
                {t(opt.key)}
              </button>
            ))}
          </div>

          {originName && (
            <button
              type="button"
              aria-label={t('chStoFilterClear', { name: originName })}
              onClick={() => void rpc('ui.chat_storage_origin', { conv: null }).catch(() => {})}
              className="ch-sto-chip"
            >
              <span>{originName}</span>
              <CloseIcon size={11} />
            </button>
          )}
        </div>

        <div className="ch-sto-bar__right">
          {bar.selecting ? (
            <>
              <span className="ch-sto-bar__picked">
                {tPlural(
                  t,
                  lang,
                  bar.selectedCount,
                  'chStoPickedOne',
                  'chStoPickedFew',
                  'chStoPickedOther',
                )}{' '}
                · {formatBytes(bar.selectedBytes, lang)}
              </span>
              {!bar.allSelected && (
                <button
                  type="button"
                  onClick={() => void rpc('ui.chat_storage_pick_all').catch(() => {})}
                  className="ch-sto-bar__btn"
                >
                  <CheckIcon size={12} />
                  <span>{t('chStoSelectAll')}</span>
                </button>
              )}
              <button
                type="button"
                onClick={() => void rpc('ui.chat_storage_pick_clear').catch(() => {})}
                className="ch-sto-bar__btn"
              >
                <span>{t('chStoSelectClear')}</span>
              </button>
              <button
                type="button"
                data-ui="chat-storage-delete-picked"
                onClick={() => void rpc('ui.chat_storage_delete_open', { ids: [] }).catch(() => {})}
                className="ch-sto-bar__danger"
              >
                <TrashIcon size={12} />
                <span>
                  {tPlural(
                    t,
                    lang,
                    bar.selectedCount,
                    'chStoDelSomeOne',
                    'chStoDelSomeFew',
                    'chStoDelSomeOther',
                  )}
                </span>
              </button>
            </>
          ) : (
            bar.hasItems && (
              <button
                type="button"
                onClick={() => void rpc('ui.chat_storage_pick_all').catch(() => {})}
                className="ch-sto-bar__btn"
              >
                <CheckIcon size={12} />
                <span>{t('chStoSelectAll')}</span>
              </button>
            )
          )}
        </div>
      </div>
    </ProfileScope>
  );
});
