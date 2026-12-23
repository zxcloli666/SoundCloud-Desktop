import { type KeyboardEvent, memo } from 'react';
import { useSlice } from '../core';
import { useLang, useT } from '../i18n';
import { openStar } from '../star';
import { BellOffIcon, LockIcon } from '../ui';
import { StarMark } from './ConversationAvatar';
import { formatRowTime, STAR_CHAT_ID, STAR_CHAT_TITLE, unreadLabel } from './format';

export { STAR_CHAT_ID };

export const StarChatRow = memo(function StarChatRow({
  selected,
  onOpen,
}: {
  selected: boolean;
  onOpen: (convId: string) => void;
}) {
  const t = useT();
  const lang = useLang();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const conv = useSlice(`chat_conv:${STAR_CHAT_ID}`, (c) => c);
  const rowTime = useSlice(`ui_chat_time:${STAR_CHAT_ID}`, (tm) => tm);
  const authPremium = useSlice('auth.session', (a) => Boolean(a?.premium));
  const subPremium = useSlice('pay.subscription', (s) => Boolean(s?.premium));
  const hasStar = authPremium || subPremium;

  const locked = !hasStar;
  const fresh = !locked && Boolean(conv && conv.unread > 0 && !conv.muted);
  const glow = perf === 'beauty';
  const preview = locked
    ? t('chStarLocked')
    : !conv?.last
      ? t('chStarWelcome')
      : conv.last.kind === 'image'
        ? t('chPrevImage')
        : conv.last.snippet;

  const activate = () => {
    if (locked) {
      openStar();
      return;
    }
    onOpen(STAR_CHAT_ID);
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
      aria-current={!locked && selected ? 'true' : undefined}
      aria-label={STAR_CHAT_TITLE}
      className="ch-row ch-row--pinned ch-row--star"
      onClick={activate}
      onKeyDown={onKeyDown}
    >
      <StarMark size={44} />
      <div className="ch-row__body">
        <div className="ch-row__top">
          <span className={fresh ? 'ch-row__title ch-row__title--fresh' : 'ch-row__title'}>
            {STAR_CHAT_TITLE}
          </span>
          {locked && (
            <span className="ch-row__meta-ico">
              <LockIcon size={11} />
            </span>
          )}
          {!locked && conv?.muted && <BellOffIcon size={11} className="ch-row__meta-ico" />}
          {!locked && conv?.last && rowTime && (
            <span className={fresh ? 'ch-row__time ch-row__time--fresh' : 'ch-row__time'}>
              {formatRowTime(rowTime, lang)}
            </span>
          )}
        </div>
        <div className="ch-row__bot">
          <span className="ch-row__prev">
            <span className="ch-row__trunc">{preview}</span>
          </span>
          {!locked && conv && (
            <span style={{ marginLeft: 'auto', flexShrink: 0 }}>
              {conv.mention ? (
                <span className={glow ? 'ch-pill ch-pill--glow' : 'ch-pill'}>@</span>
              ) : conv.unread > 0 ? (
                <span
                  className={
                    conv.muted ? 'ch-pill ch-pill--dim' : glow ? 'ch-pill ch-pill--glow' : 'ch-pill'
                  }
                >
                  {unreadLabel(conv.unread)}
                </span>
              ) : null}
            </span>
          )}
        </div>
      </div>
    </div>
  );
});
