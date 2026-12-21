import { memo } from 'react';
import { rpc, usePageVisible, useSlice } from '../core';
import { useT } from '../i18n';
import { ChatsIcon, MessageCircleIcon } from '../ui';

export const EmptyThread = memo(function EmptyThread() {
  const t = useT();
  const visible = usePageVisible();
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');

  return (
    <div className="ch-empty-thread">
      {visible && perf === 'beauty' && (
        <div aria-hidden="true" className="ch-empty-thread__bloom" />
      )}
      <div className="ch-empty-thread__mark">
        <span className="ch-empty-thread__box">
          <ChatsIcon size={30} />
        </span>
        <span className="ch-empty-thread__bubble">
          <MessageCircleIcon size={20} />
        </span>
      </div>
      <p style={{ margin: 0, fontSize: 14, fontWeight: 600, color: 'rgb(var(--ink) / 0.6)' }}>
        {t('chPick')}
      </p>
      <button
        type="button"
        className="ch-accent-pill"
        onClick={() => void rpc('ui.chat_open_new').catch(() => {})}
      >
        {t('chNewChat')}
      </button>
    </div>
  );
});
