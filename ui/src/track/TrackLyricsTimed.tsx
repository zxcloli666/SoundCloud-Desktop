import { memo } from 'react';
import { rpc, useSlice } from '../core';
import { useT } from '../i18n';
import { Avatar, formatTime, imageProxyUrl } from '../ui';

const TimedCommentRow = memo(function TimedCommentRow({
  commentUrn,
  active,
}: {
  commentUrn: string;
  active: boolean;
}) {
  const comment = useSlice(`comment:${commentUrn}`, (c) => c);
  if (!comment) return null;
  const ts = (comment.timestamp ?? 0) / 1000;
  return (
    <button
      type="button"
      data-active={active ? 'true' : undefined}
      className={active ? 'tr-timed-item is-active' : 'tr-timed-item'}
      onClick={() => void rpc('ui.track_seek', { seconds: ts }).catch(() => {})}
    >
      <Avatar
        src={imageProxyUrl(comment.user.avatar_url, 'small')}
        alt={comment.user.username}
        size={28}
      />
      <div className="tr-timed-item__body">
        <div className="tr-timed-item__head">
          <strong>{comment.user.username}</strong>
          <span className="tr-timed-item__ts">{formatTime(ts)}</span>
        </div>
        <p>{comment.body}</p>
      </div>
    </button>
  );
});

export const TimedCommentsView = memo(function TimedCommentsView({ urn }: { urn: string }) {
  const t = useT();
  const timeline = useSlice('lyrics.comments', (c) => c);
  const items = timeline?.track === urn ? timeline.items : [];
  const active = timeline?.track === urn ? (timeline.active ?? -1) : -1;

  if (timeline?.loading && items.length === 0) {
    return <p className="tr-lyrics__hint">{t('trLyricsLoading')}</p>;
  }
  if (items.length === 0) {
    return <p className="tr-lyrics__hint">{t('trLyricsTimedEmpty')}</p>;
  }
  return (
    <div className="tr-lyrics__scroll tr-timed-list">
      {items.map((cUrn, idx) => (
        <TimedCommentRow key={cUrn} commentUrn={cUrn} active={idx === active} />
      ))}
    </div>
  );
});
