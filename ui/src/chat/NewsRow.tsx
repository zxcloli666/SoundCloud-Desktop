import { type KeyboardEvent, memo } from 'react';
import { useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { ConversationAvatar } from './ConversationAvatar';
import { formatRowTime, unreadLabel } from './format';

export const NewsRow = memo(function NewsRow({
  selected,
  onOpen,
}: {
  selected: boolean;
  onOpen: () => void;
}) {
  const t = useT();
  const lang = useLang();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const channel = useSlice('news.channel', (c) => c);
  const rowTime = useSlice('ui_chat_time:news', (tm) => tm);
  if (!channel || channel.total <= 0) return null;

  const title = channel.title.trim() || t('chNewsTitle');
  const snippet = channel.last?.snippet || channel.last?.title || t('chNewsSubtitle');
  const fresh = channel.unread > 0;

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onOpen();
    }
  };

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui="chat-row"
      data-kind="news"
      aria-current={selected ? 'true' : undefined}
      onClick={onOpen}
      onKeyDown={onKeyDown}
      className="ch-row ch-row--pinned"
    >
      {fresh && !selected && <span aria-hidden="true" className="ch-row__bar" />}
      <ConversationAvatar kind="news" src={null} name={title} size={44} />
      <div className="ch-row__body">
        <div className="ch-row__top">
          <span className={fresh ? 'ch-row__title ch-row__title--fresh' : 'ch-row__title'}>
            {title}
          </span>
          {rowTime && (
            <span className={fresh ? 'ch-row__time ch-row__time--fresh' : 'ch-row__time'}>
              {formatRowTime(rowTime, lang)}
            </span>
          )}
        </div>
        <div className="ch-row__bot">
          <span className="ch-row__prev">
            <span className="ch-row__trunc">{snippet}</span>
          </span>
          {fresh && (
            <span className={perf === 'beauty' ? 'ch-pill ch-pill--glow' : 'ch-pill'}>
              {unreadLabel(channel.unread)}
            </span>
          )}
        </div>
      </div>
    </div>
  );
});
