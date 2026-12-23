import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { MineOrder } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { CloseIcon, formatBytes, TrashIcon } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { tPlural } from '../threadFormat';
import { convFallbackKey } from './ChatUsageList';
import { shallowEq } from './storageUtils';

const ORDERS: readonly {
  id: MineOrder;
  key: 'chStoOrderNew' | 'chStoOrderOld' | 'chStoOrderBig';
}[] = [
  { id: 'new', key: 'chStoOrderNew' },
  { id: 'old', key: 'chStoOrderOld' },
  { id: 'big', key: 'chStoOrderBig' },
];

const OrderSwitch = memo(function OrderSwitch({ order }: { order: MineOrder }) {
  const t = useT();
  return (
    <div role="radiogroup" aria-label={t('chStoOrderLabel')} className="ch-sto-order">
      {ORDERS.map((opt) => (
        <button
          key={opt.id}
          type="button"
          role="radio"
          aria-checked={order === opt.id}
          onClick={() => void rpc('ui.chat_storage_order', { order: opt.id }).catch(() => {})}
          className={order === opt.id ? 'ch-sto-order__btn is-active' : 'ch-sto-order__btn'}
        >
          {t(opt.key)}
        </button>
      ))}
    </div>
  );
});

const OriginChip = memo(function OriginChip() {
  const t = useT();
  const origin = useSlice('ui.chat_storage_summary', (s) => s?.origin ?? null);
  if (!origin) return null;
  const name = origin.gone
    ? t('chStoChatsGoneChat')
    : origin.title || t(convFallbackKey(origin.kind));
  return (
    <button
      type="button"
      aria-label={t('chStoFilterClear', { name })}
      onClick={() => void rpc('ui.chat_storage_origin', { conv: null }).catch(() => {})}
      className="ch-sto-chip"
    >
      <ConversationAvatar
        id={origin.id}
        kind={origin.kind}
        src={origin.avatar}
        name={name}
        size={22}
      />
      <span className="ch-sto-chip__name">{name}</span>
      <CloseIcon size={11} />
    </button>
  );
});

export const GridToolbar = memo(function GridToolbar() {
  const t = useT();
  const lang = useLang();
  const bar = useSlice(
    'ui.chat_storage_summary',
    (s) =>
      s
        ? {
            order: s.order,
            selecting: s.selecting,
            selectedCount: s.selected_count,
            selectedBytes: s.selected_bytes,
            allSelected: s.all_selected,
            hasItems: s.has_items,
          }
        : null,
    shallowEq,
  );
  if (!bar) return null;

  const toggleAll = () => {
    const call = bar.allSelected
      ? rpc('ui.chat_storage_pick_clear')
      : rpc('ui.chat_storage_pick_all');
    void call.catch(() => {});
  };

  return (
    <ProfileScope id="chat-storage-toolbar">
      <div data-ui="chat-storage-toolbar" className="ch-sto-bar">
        <div className="ch-sto-bar__left">
          <OrderSwitch order={bar.order} />
          <OriginChip />
        </div>

        <div className="ch-sto-bar__right">
          {bar.selecting && (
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
          )}
          <button
            type="button"
            disabled={!bar.hasItems}
            onClick={toggleAll}
            className="ch-sto-bar__btn"
          >
            {bar.allSelected ? t('chStoSelectClear') : t('chStoSelectAll')}
          </button>
          <button
            type="button"
            data-ui="chat-storage-delete"
            disabled={!bar.selecting}
            onClick={() => void rpc('ui.chat_storage_delete_open', { ids: [] }).catch(() => {})}
            className="ch-sto-bar__danger"
          >
            <TrashIcon size={13} />
            <span>
              {bar.selecting
                ? tPlural(
                    t,
                    lang,
                    bar.selectedCount,
                    'chStoDelSomeOne',
                    'chStoDelSomeFew',
                    'chStoDelSomeOther',
                  )
                : t('chStoDelAction')}
            </span>
            <kbd className="ch-sto-bar__kbd">Del</kbd>
          </button>
        </div>
      </div>
    </ProfileScope>
  );
});
