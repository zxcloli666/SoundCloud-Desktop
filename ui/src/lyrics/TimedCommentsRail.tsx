import { memo, useEffect, useRef } from 'react';
import { useSlice, watchSlice } from '../core';
import type { CommentsTimeline } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import {
  Avatar,
  formatRelativeAge,
  formatTime,
  imageProxyUrl,
  LoaderIcon,
  MessageCircleIcon,
  usePerfGates,
} from '../ui';
import './TimedCommentsRail.css';

const EMPTY_ITEMS: ReadonlyArray<string> = [];

const TimedCommentRow = memo(function TimedCommentRow({
  commentUrn,
  onSeek,
}: {
  commentUrn: string;
  onSeek: (seconds: number) => void;
}) {
  const comment = useSlice(`comment:${commentUrn}`, (c) => c);
  if (!comment) return null;
  const ts = (comment.timestamp ?? 0) / 1000;
  return (
    <button type="button" className="ly-tc-card" onClick={() => onSeek(ts)}>
      <Avatar
        src={imageProxyUrl(comment.user.avatar_url, 'small')}
        alt={comment.user.username}
        size={34}
      />
      <div className="ly-tc-card__body">
        <div className="ly-tc-card__head">
          <strong className="ly-tc-card__name">
            <StyledNick userId={comment.user.urn} name={comment.user.username} compact />
          </strong>
          <span className="ly-tc-card__ts">{formatTime(ts)}</span>
          {comment.created_at && (
            <span className="ly-tc-card__age">{formatRelativeAge(comment.created_at)}</span>
          )}
        </div>
        <p className="ly-tc-card__text">{comment.body}</p>
      </div>
    </button>
  );
});

export const TimedCommentsRail = memo(function TimedCommentsRail({
  urn,
  onSeek,
  variant = 'panel',
}: {
  urn: string;
  onSeek: (seconds: number) => void;
  variant?: 'panel' | 'compact';
}) {
  const t = useT();
  const gates = usePerfGates();
  const loading = useSlice('lyrics.comments', (c) => (c?.track === urn ? c.loading : true));
  const items = useSlice('lyrics.comments', (c) => (c?.track === urn ? c.items : EMPTY_ITEMS));
  const containerRef = useRef<HTMLDivElement | null>(null);
  const rowRefs = useRef<HTMLElement[]>([]);
  const lastActiveRef = useRef(-1);

  useEffect(() => {
    void items;
    const container = containerRef.current;
    if (!container) return;
    rowRefs.current = Array.from(container.querySelectorAll<HTMLElement>('.ly-tc-row'));
    lastActiveRef.current = -1;

    const applyTimeline = (timeline: CommentsTimeline | undefined) => {
      const rows = rowRefs.current;
      if (rows.length === 0) return;
      const active = timeline?.track === urn && timeline.active != null ? timeline.active : -1;
      const focus = Math.max(active, 0);

      for (let i = 0; i < rows.length; i += 1) {
        const el = rows[i];
        if (!el) continue;
        const state = i < active ? 'past' : i === active ? 'active' : 'future';
        if (el.dataset.state !== state) el.dataset.state = state;
        if (variant === 'panel') {
          const distance = Math.abs(i - focus);
          const scale = Math.max(0.9, 1 - distance * 0.035);
          const opacity =
            state === 'active' ? 1 : Math.max(0.28, distance === 0 ? 0.94 : 1 - distance * 0.15);
          const blurPx = gates.blur(distance >= 4 ? 1.5 : distance >= 2 ? 0.6 : 0);
          el.style.transform = `scale(${scale.toFixed(3)}) translateZ(0)`;
          el.style.opacity = opacity.toFixed(3);
          el.style.filter = blurPx > 0 ? `blur(${blurPx}px)` : 'none';
        }
      }

      if (active !== lastActiveRef.current) {
        lastActiveRef.current = active;
        const targetEl = rows[focus];
        if (targetEl) {
          const anchor = variant === 'compact' ? 0.36 : 0.5;
          const top =
            targetEl.offsetTop - container.clientHeight * anchor + targetEl.clientHeight / 2;
          container.scrollTo({ top: Math.max(0, top), behavior: 'smooth' });
        }
      }
    };

    return watchSlice('lyrics.comments', applyTimeline);
  }, [urn, items, variant, gates]);

  if (loading && items.length === 0) {
    return (
      <div className="ly-tc-empty">
        <LoaderIcon size={24} className="ly-spin" />
        <p>{t('trTimedComments')}</p>
      </div>
    );
  }

  if (items.length === 0) {
    return (
      <div className="ly-tc-empty">
        <MessageCircleIcon size={36} />
        <p>{t('trLyricsTimedEmpty')}</p>
      </div>
    );
  }

  return (
    <div className={variant === 'compact' ? 'ly-tc-wrap ly-tc-wrap--compact' : 'ly-tc-wrap'}>
      <div ref={containerRef} className="ly-tc-scroll">
        {items.map((commentUrn) => (
          <div key={commentUrn} className="ly-tc-row">
            <TimedCommentRow commentUrn={commentUrn} onSeek={onSeek} />
          </div>
        ))}
      </div>
    </div>
  );
});
