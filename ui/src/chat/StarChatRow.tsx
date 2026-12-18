import { type KeyboardEvent, memo } from 'react';
import { useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { openStar } from '../star';
import { LockIcon, SparklesIcon } from '../ui';
import { formatRowTime } from './format';

export const STAR_CHAT_ID = '00000000-0000-7000-8000-737461726368';

export const StarChatRow = memo(function StarChatRow({
  selected,
  onOpen,
}: {
  selected: boolean;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const lang = useLang();
  const conv = useSlice(`chat_conv:${STAR_CHAT_ID}`, (c) => c);
  const rowTime = useSlice(`ui_chat_time:${STAR_CHAT_ID}`, (tm) => tm);
  const authPremium = useSlice('auth.session', (a) => Boolean(a?.premium));
  const subPremium = useSlice('pay.subscription', (s) => Boolean(s?.premium));
  const hasStar = authPremium || subPremium;

  const locked = !hasStar;
  const preview = locked
    ? 'Чат для подписчиков STAR'
    : !conv
      ? 'Подключение к STAR Club...'
      : !conv.last
        ? 'Добро пожаловать в STAR Club'
        : conv.last.kind === 'image'
          ? t('chPrevImage')
          : conv.last.snippet;

  const activate = () => {
    if (locked) {
      openStar();
      return;
    }
    if (conv) {
      onOpen(STAR_CHAT_ID);
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      activate();
    }
  };

  return (
    <div
      role="button"
      tabIndex={0}
      data-ui="chat-row"
      data-chat-star="true"
      aria-selected={!locked && selected}
      className={
        !locked && selected
          ? 'ch-row is-public is-star-chat is-selected'
          : 'ch-row is-public is-star-chat'
      }
      onClick={activate}
      onKeyDown={onKeyDown}
    >
      <div
        className="ch-avatar ch-avatar--star"
        style={{
          width: 40,
          height: 40,
          borderRadius: 12,
          display: 'grid',
          placeItems: 'center',
          background: 'linear-gradient(135deg, #f59e0b, #ec4899 55%, #8b5cf6)',
          color: '#fff',
          boxShadow: '0 4px 14px rgba(236, 72, 153, 0.28)',
          flexShrink: 0,
        }}
      >
        <SparklesIcon size={18} />
      </div>
      <div className="ch-row__body">
        <div className="ch-row__top">
          <span className="ch-row__name">
            <span>STAR Club</span>
            {locked && (
              <span style={{ opacity: 0.7, marginLeft: 4, display: 'inline-flex' }}>
                <LockIcon size={11} />
              </span>
            )}
          </span>
          {!locked && conv?.last && rowTime && (
            <span className="ch-row__time">{formatRowTime(rowTime, lang)}</span>
          )}
        </div>
        <div className="ch-row__bot">
          <span className="ch-row__prev">{preview}</span>
          {!locked && conv && conv.unread > 0 && (
            <span className="ch-row__badge">{conv.unread > 99 ? '99+' : conv.unread}</span>
          )}
        </div>
      </div>
    </div>
  );
});
