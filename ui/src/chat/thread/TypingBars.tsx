import { memo } from 'react';
import { usePageVisible, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { tPlural } from '../threadFormat';

export const TypingBars = memo(function TypingBars({
  convId,
  groupLike,
}: {
  convId: string;
  groupLike: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const visible = usePageVisible();
  const typing = useSlice(`chat_typing:${convId}`, (v) => v);

  if (!typing || (typing.names.length === 0 && typing.more === 0)) return null;

  const total = typing.names.length + typing.more;
  let label: string;
  if (total > 1) {
    label = tPlural(
      t,
      lang,
      total,
      'chThTypingManyOne',
      'chThTypingManyFew',
      'chThTypingManyOther',
    );
  } else if (groupLike && typing.names[0]) {
    label = t('chThTypingNamed', { name: typing.names[0] });
  } else {
    label = t('chThTypingOne');
  }

  return (
    <span data-ui="chat-typing" className={visible ? 'ch-typing' : 'ch-typing is-paused'}>
      <span aria-hidden="true" className="ch-typing__bars">
        <span />
        <span />
        <span />
      </span>
      <span className="ch-typing__text">{label}</span>
    </span>
  );
});
