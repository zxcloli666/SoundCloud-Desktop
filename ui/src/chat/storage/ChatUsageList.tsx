import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatStorageConvRowView } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { type MessageKey, useLang, useT } from '../../i18n';
import { CheckIcon, ChevronDownIcon, formatBytes, MessageCircleIcon } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { tPlural } from '../threadFormat';
import { StoragePanelTitle } from './StoragePanelTitle';

const EMPTY_ROWS: readonly ChatStorageConvRowView[] = [];

interface UsageSlice {
  rows: readonly ChatStorageConvRowView[];
  expanded: boolean;
  hiddenCount: number;
}

function usageEqual(a: UsageSlice, b: UsageSlice): boolean {
  if (a === b) return true;
  if (a.expanded !== b.expanded || a.hiddenCount !== b.hiddenCount) return false;
  if (a.rows.length !== b.rows.length) return false;
  for (let i = 0; i < a.rows.length; i += 1) {
    const x = a.rows[i]!;
    const y = b.rows[i]!;
    if (
      x.id !== y.id ||
      x.bytes !== y.bytes ||
      x.files !== y.files ||
      x.share_milli !== y.share_milli ||
      x.active !== y.active ||
      x.title !== y.title ||
      x.kind !== y.kind ||
      x.avatar !== y.avatar ||
      x.gone !== y.gone
    ) {
      return false;
    }
  }
  return true;
}

export function convFallbackKey(kind: ChatStorageConvRowView['kind']): MessageKey {
  if (kind === 'self') return 'chThSaved';
  if (kind === 'room') return 'chRoom';
  return 'chStoChatsSomeChat';
}

const UsageRow = memo(function UsageRow({ row }: { row: ChatStorageConvRowView }) {
  const t = useT();
  const lang = useLang();
  const title = row.gone ? t('chStoChatsGoneChat') : row.title || t(convFallbackKey(row.kind));
  const share = Math.min(1, Math.max(0, row.share_milli / 1000));
  const filesLabel = row.gone
    ? t('chStoChatsGone')
    : tPlural(t, lang, row.files, 'chStoFilesOne', 'chStoFilesFew', 'chStoFilesOther');

  return (
    <button
      type="button"
      data-ui="chat-storage-chat"
      aria-pressed={row.active}
      onClick={() =>
        void rpc('ui.chat_storage_origin', { conv: row.active ? null : row.id }).catch(() => {})
      }
      className={row.active ? 'ch-sto-usage__row is-active' : 'ch-sto-usage__row'}
    >
      <span className={row.gone ? 'ch-sto-usage__av is-gone' : 'ch-sto-usage__av'}>
        <ConversationAvatar id={row.id} kind={row.kind} src={row.avatar} name={title} size={32} />
        {row.active && (
          <span className="ch-sto-usage__check">
            <CheckIcon size={10} />
          </span>
        )}
      </span>
      <span className="ch-sto-usage__body">
        <span className="ch-sto-usage__top">
          <span className={row.gone ? 'ch-sto-usage__name is-gone' : 'ch-sto-usage__name'}>
            {title}
          </span>
          <span className="ch-sto-usage__size">{formatBytes(row.bytes, lang)}</span>
        </span>
        <span className="ch-sto-usage__bottom">
          <span className="ch-sto-usage__bar">
            <span
              className={row.gone ? 'ch-sto-usage__fill is-gone' : 'ch-sto-usage__fill'}
              style={{ transform: `scaleX(${share})` }}
            />
          </span>
          <span className="ch-sto-usage__files">{filesLabel}</span>
        </span>
      </span>
    </button>
  );
});

export const ChatUsageList = memo(function ChatUsageList() {
  const t = useT();
  const lang = useLang();
  const usage = useSlice(
    'ui.chat_storage_summary',
    (s): UsageSlice => ({
      rows: s?.conversations ?? EMPTY_ROWS,
      expanded: s?.usage_expanded ?? false,
      hiddenCount: s?.usage_hidden_count ?? 0,
    }),
    usageEqual,
  );

  if (usage.rows.length === 0) return null;

  return (
    <ProfileScope id="chat-storage-usage">
      <section data-ui="chat-storage-chats" className="ch-sto-card ch-sto-card--list">
        <StoragePanelTitle icon={<MessageCircleIcon size={13} />} title={t('chStoChatsTitle')} />
        <div className="ch-sto-usage">
          {usage.rows.map((row) => (
            <UsageRow key={row.id} row={row} />
          ))}
        </div>
        {usage.hiddenCount > 0 && (
          <button
            type="button"
            aria-expanded={usage.expanded}
            onClick={() => void rpc('ui.chat_storage_usage_toggle').catch(() => {})}
            className="ch-sto-usage__more"
          >
            {usage.expanded
              ? t('chStoChatsLess')
              : tPlural(
                  t,
                  lang,
                  usage.hiddenCount,
                  'chStoChatsMoreOne',
                  'chStoChatsMoreFew',
                  'chStoChatsMoreOther',
                )}
            <span className={usage.expanded ? 'ch-sto-usage__chev is-open' : 'ch-sto-usage__chev'}>
              <ChevronDownIcon size={13} />
            </span>
          </button>
        )}
      </section>
    </ProfileScope>
  );
});
