import { type MouseEvent, memo, useCallback, useEffect, useMemo, useRef } from 'react';
import { rpc, useSlice } from '../core';
import type { TrackCommentItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { formatCount, HeartIcon, MessageCircleIcon, PlayIcon, SafeImg, TrashIcon } from '../ui';
import { RichText } from './RichText';
import { CommentComposer } from './TrackComposer';
import './TrackComments.css';

type CommentLabels = {
  deleteComment: string;
  likeComment: string;
};

const CommentLikeLeaf = memo(function CommentLikeLeaf({
  commentUrn,
  enabled,
  label,
}: {
  commentUrn: string;
  enabled: boolean;
  label: string;
}) {
  const state = useSlice(`comment_like:${commentUrn}`, (v) => v);
  if (!enabled) return null;
  const liked = state?.liked ?? false;
  const count = state?.count ?? 0;

  return (
    <button
      type="button"
      data-ui="comment-like"
      data-active={liked ? 'true' : undefined}
      data-like-urn={commentUrn}
      data-liked={liked ? '1' : '0'}
      aria-label={label}
      className={liked ? 'tr-cmt-like is-liked' : 'tr-cmt-like'}
    >
      <HeartIcon size={12} filled={liked} />
      {count > 0 && <span>{formatCount(count)}</span>}
    </button>
  );
});

const CommentRow = memo(function CommentRow({
  item,
  mobileButtons,
  labels,
  onSeek,
}: {
  item: TrackCommentItem;
  mobileButtons: boolean;
  labels: CommentLabels;
  onSeek: (sec: number) => void;
}) {
  return (
    <div className="tr-cmt-wrap">
      <article data-ui="comment" className={item.pending ? 'tr-cmt is-pending' : 'tr-cmt'}>
        <button
          type="button"
          data-author-urn={item.author_urn || undefined}
          className="tr-cmt__av"
          aria-label={item.author_name}
        >
          <SafeImg
            src={item.author_avatar_proxy}
            alt=""
            width={34}
            height={34}
            decoding="async"
            loading="lazy"
            draggable={false}
            className="tr-cmt__img"
            fallback={
              <span className="tr-cmt__init" aria-hidden="true">
                {item.author_initials}
              </span>
            }
          />
        </button>
        <div className="tr-cmt__main">
          <div className="tr-cmt__head">
            <button
              type="button"
              data-author-urn={item.author_urn || undefined}
              className="tr-cmt__author"
            >
              <StyledNick userId={item.author_urn} name={item.author_name} compact />
            </button>
            {item.age_label && <span className="tr-cmt__age">{item.age_label}</span>}
            <div className="tr-cmt__actions">
              {item.can_delete && (
                <button
                  type="button"
                  data-ui="comment-delete"
                  data-del-urn={item.urn}
                  aria-label={labels.deleteComment}
                  title={labels.deleteComment}
                  className="tr-cmt-del"
                >
                  <TrashIcon size={12} />
                </button>
              )}
              <CommentLikeLeaf
                commentUrn={item.urn}
                enabled={mobileButtons && !item.pending}
                label={labels.likeComment}
              />
              {item.timestamp_label && item.timestamp_sec != null && (
                <button type="button" data-seek-sec={item.timestamp_sec} className="tr-cmt-ts">
                  <PlayIcon size={8} />
                  <span>{item.timestamp_label}</span>
                </button>
              )}
            </div>
          </div>
          <p className="tr-cmt__body">
            {item.body_parts.length === 0 ? (
              item.body
            ) : (
              <RichText parts={item.body_parts} onSeek={onSeek} />
            )}
          </p>
        </div>
      </article>
    </div>
  );
});

export const TrackCommentsSection = memo(function TrackCommentsSection() {
  const t = useT();
  const data = useSlice('ui.track_comments', (v) => v);

  const onSeek = useCallback((seconds: number) => {
    void rpc('ui.track_seek', { seconds }).catch(() => {});
  }, []);

  const onNearEnd = useCallback(() => {
    void rpc('ui.track_comments_more').catch(() => {});
  }, []);

  const onListClick = useCallback(
    (e: MouseEvent<HTMLDivElement>) => {
      const target = (e.target as HTMLElement | null)?.closest<HTMLElement>(
        '[data-author-urn], [data-del-urn], [data-like-urn], [data-seek-sec]',
      );
      if (!target) return;
      const author = target.dataset.authorUrn;
      if (author) {
        navigate(`/user/${encodeURIComponent(author)}`);
        return;
      }
      const delUrn = target.dataset.delUrn;
      if (delUrn) {
        void rpc('ui.track_delete_comment', { comment: delUrn }).catch(() => {});
        return;
      }
      const likeUrn = target.dataset.likeUrn;
      if (likeUrn) {
        const liked = target.dataset.liked === '1';
        void rpc('ui.track_like_comment', { comment: likeUrn, on: !liked }).catch(() => {});
        return;
      }
      const seekSec = target.dataset.seekSec;
      if (seekSec) {
        const sec = Number(seekSec);
        if (Number.isFinite(sec)) onSeek(sec);
      }
    },
    [onSeek],
  );

  const labels = useMemo<CommentLabels>(
    () => ({
      deleteComment: t('trDeleteComment'),
      likeComment: t('trLikeComment'),
    }),
    [t],
  );

  const mobileButtons = data?.mobile_buttons ?? false;
  const sentinelRef = useRef<HTMLDivElement | null>(null);
  const canLoadMore = Boolean(data?.has_more && !data?.loading_more);

  useEffect(() => {
    if (!canLoadMore) return;
    const el = sentinelRef.current;
    if (!el || typeof IntersectionObserver === 'undefined') return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) onNearEnd();
      },
      { rootMargin: '360px 0px' },
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, [canLoadMore, onNearEnd]);

  if (!data?.urn) return null;

  return (
    <section className="tr-comments">
      <div className="tr-comments__head">
        <MessageCircleIcon size={16} />
        <h2>{t('trListenersVoices')}</h2>
        {data.total_count != null && (
          <span className="tr-comments__count">{formatCount(data.total_count)}</span>
        )}
      </div>

      <CommentComposer urn={data.urn} posting={data.posting} />

      {data.loading ? (
        <div className="tr-comments__empty">
          <span className="ui-save-spin" aria-hidden="true" />
        </div>
      ) : data.items.length === 0 ? (
        <div className="tr-comments__empty">
          <span className="tr-comments__empty-ico">
            <MessageCircleIcon size={22} />
          </span>
          <p>{t('trNoComments')}</p>
        </div>
      ) : (
        <div data-ui="comments" className="tr-comments__list" onClick={onListClick}>
          <div className="tr-comments__items">
            {data.items.map((item) => (
              <CommentRow
                key={item.urn}
                item={item}
                mobileButtons={mobileButtons}
                labels={labels}
                onSeek={onSeek}
              />
            ))}
          </div>
          {data.has_more && (
            <div ref={sentinelRef} className="tr-comments__more">
              <button
                type="button"
                disabled={data.loading_more}
                onClick={onNearEnd}
                className="tr-comments__more-btn"
              >
                {t('trLoadMoreComments')}
              </button>
            </div>
          )}
        </div>
      )}
    </section>
  );
});
