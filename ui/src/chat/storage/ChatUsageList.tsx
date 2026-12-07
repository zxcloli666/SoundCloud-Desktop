import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatStorageConvRowView } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { formatBytes } from '../../ui';
import { ConversationAvatar } from '../ConversationAvatar';
import { tPlural } from '../threadFormat';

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
      x.shareMilli !== y.shareMilli ||
      x.active !== y.active ||
      x.title !== y.title ||
      x.avatar !== y.avatar ||
      x.gone !== y.gone
    ) {
      return false;
    }
  }
  return true;
}

export const ChatUsageList = memo(function ChatUsageList() {
  const t = useT();
  const lang = useLang();
  const usage = useSlice(
    'ui.chat_storage_summary',
    (s): UsageSlice => ({
      rows: s?.conversations ?? EMPTY_ROWS,
      expanded: s?.usageExpanded ?? false,
      hiddenCount: s?.usageHiddenCount ?? 0,
    }),
    usageEqual,
  );

  if (usage.rows.length === 0) return null;

  return (
    <ProfileScope id="chat-storage-usage">
      <section data-ui="chat-storage-usage" className="ch-sto-card">
        <div className="ch-sto-card__head">
          <h2 className="ch-sto-card__title">{t('chStoChatsTitle')}</h2>
        </div>
        <div className="ch-sto-usage">
          {usage.rows.map((row) => {
            const title = row.gone
              ? t('chStoChatsGoneChat')
              : row.title || (row.kind === 'self' ? t('chThSaved') : t('chStoChatsSomeChat'));
            const filesLabel = tPlural(
              t,
              lang,
              row.files,
              'chStoFilesOne',
              'chStoFilesFew',
              'chStoFilesOther',
            );
            const pct = Math.min(100, Math.max(2, row.shareMilli / 10));

            return (
              <button
                key={row.id}
                type="button"
                aria-pressed={row.active}
                onClick={() =>
                  void rpc('ui.chat_storage_origin', { conv: row.active ? null : row.id }).catch(
                    () => {},
                  )
                }
                className={row.active ? 'ch-sto-usage__row is-active' : 'ch-sto-usage__row'}
              >
                <ConversationAvatar kind={row.kind} src={row.avatar} name={title} size={32} />
                <div className="ch-sto-usage__body">
                  <div className="ch-sto-usage__top">
                    <span className="ch-sto-usage__name">{title}</span>
                    <span className="ch-sto-usage__meta">
                      {filesLabel} · {formatBytes(row.bytes, lang)}
                    </span>
                  </div>
                  <div className="ch-sto-usage__bar">
                    <span className="ch-sto-usage__fill" style={{ width: `${pct}%` }} />
                  </div>
                </div>
              </button>
            );
          })}
        </div>
        {usage.hiddenCount > 0 && (
          <button
            type="button"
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
          </button>
        )}
      </section>
    </ProfileScope>
  );
});
