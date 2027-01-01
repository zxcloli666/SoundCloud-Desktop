import { memo } from 'react';
import { useCapabilities, usePageVisible } from '../../core';
import type { ConversationKind } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { openStar } from '../../star';
import { ChatsIcon, RefreshIcon, SparklesIcon, TriangleAlertIcon } from '../../ui';
import { StarMark } from '../ConversationAvatar';

const SKELETON_ROWS = [
  { mine: false, w: 58 },
  { mine: false, w: 42 },
  { mine: true, w: 52 },
  { mine: false, w: 66 },
  { mine: true, w: 38 },
  { mine: true, w: 60 },
];

export const ThreadSkeleton = memo(function ThreadSkeleton() {
  const visible = usePageVisible();
  return (
    <div data-ui="chat-thread-skeleton" className={visible ? 'ch-th-skel' : 'ch-th-skel is-paused'}>
      {SKELETON_ROWS.map((row, idx) => (
        <div key={idx} className={row.mine ? 'ch-th-skel__row is-mine' : 'ch-th-skel__row'}>
          {!row.mine && <span className="ch-th-skel__av" />}
          <span className="ch-th-skel__bub" style={{ width: `${row.w}%` }} />
        </div>
      ))}
    </div>
  );
});

export const ThreadEmpty = memo(function ThreadEmpty({ kind }: { kind: ConversationKind }) {
  const t = useT();
  const copy =
    kind === 'self'
      ? t('chThEmptySaved')
      : kind === 'public'
        ? t('chPubEmpty')
        : t('chThEmptyChat');
  return (
    <div data-ui="chat-thread-empty" className="ch-th-state">
      <span className="ch-th-state__ico">
        <ChatsIcon size={24} />
      </span>
      <p className="ch-th-state__text">{copy}</p>
    </div>
  );
});

export const ThreadFailed = memo(function ThreadFailed({ onRetry }: { onRetry: () => void }) {
  const t = useT();
  return (
    <div data-ui="chat-thread-failed" className="ch-th-state">
      <span className="ch-th-state__ico">
        <TriangleAlertIcon size={22} />
      </span>
      <p className="ch-th-state__text">{t('chThLoadFailed')}</p>
      <button type="button" onClick={onRetry} className="ch-btn ch-btn--accent">
        <RefreshIcon size={13} />
        <span>{t('chThRetry')}</span>
      </button>
    </div>
  );
});

export const ThreadGone = memo(function ThreadGone() {
  const t = useT();
  return (
    <div data-ui="chat-thread-gone" className="ch-th-state">
      <span className="ch-th-state__ico">
        <TriangleAlertIcon size={22} />
      </span>
      <p className="ch-th-state__text">{t('chThNotMember')}</p>
    </div>
  );
});

export const StarChatGate = memo(function StarChatGate() {
  const t = useT();
  const caps = useCapabilities();
  return (
    <div data-ui="chat-star-gate" className="ch-th-state">
      <StarMark size={48} />
      <p className="ch-th-state__title">{t('chStarGateTitle')}</p>
      <p className="ch-th-state__text">{t('chStarGateDesc')}</p>
      {caps.payments && (
        <button type="button" onClick={() => openStar()} className="ch-btn ch-btn--accent">
          <SparklesIcon size={13} />
          <span>{t('chStarOpen')}</span>
        </button>
      )}
    </div>
  );
});
