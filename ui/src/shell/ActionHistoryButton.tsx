import { memo, useCallback, useRef, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { ActionHistoryItem } from '../core/gen/rpc';
import { type MessageKey, useLang, useT } from '../i18n';
import { navigate } from '../router';
import {
  ClockIcon,
  DislikeIcon,
  HeartIcon,
  ListMusicIcon,
  ListPlusIcon,
  Menu,
  MessageCircleIcon,
  StarIcon,
  TrashIcon,
  UsersIcon,
} from '../ui';
import './ActionHistoryButton.css';

const ACTION_KEYS: Record<string, MessageKey> = {
  track_like: 'actionHistoryTrackLike',
  track_unlike: 'actionHistoryTrackUnlike',
  playlist_like: 'actionHistoryPlaylistLike',
  playlist_unlike: 'actionHistoryPlaylistUnlike',
  track_superlike: 'actionHistoryTrackSuperlike',
  track_unsuperlike: 'actionHistoryTrackUnsuperlike',
  track_dislike: 'actionHistoryTrackDislike',
  track_undislike: 'actionHistoryTrackUndislike',
  user_follow: 'actionHistoryUserFollow',
  user_unfollow: 'actionHistoryUserUnfollow',
  playlist_create: 'actionHistoryPlaylistCreate',
  playlist_edit: 'actionHistoryPlaylistEdit',
  playlist_delete: 'actionHistoryPlaylistDelete',
  playlist_track_add: 'actionHistoryPlaylistTrackAdd',
  playlist_track_remove: 'actionHistoryPlaylistTrackRemove',
  track_delete: 'actionHistoryTrackDelete',
  comment_post: 'actionHistoryCommentPost',
  comment_delete: 'actionHistoryCommentDelete',
};

export function routeForUrn(urn: string | null | undefined): string | null {
  if (!urn) return null;
  if (urn.startsWith('soundcloud:tracks:')) return `/track/${encodeURIComponent(urn)}`;
  if (urn.startsWith('soundcloud:playlists:')) return `/playlist/${encodeURIComponent(urn)}`;
  if (urn.startsWith('soundcloud:users:') || urn.startsWith('scd:users:')) {
    return `/user/${encodeURIComponent(urn)}`;
  }
  return null;
}

function actionIcon(action: string) {
  switch (action) {
    case 'track_like':
    case 'playlist_like':
      return <HeartIcon size={13} filled />;
    case 'track_unlike':
    case 'playlist_unlike':
      return <HeartIcon size={13} />;
    case 'track_superlike':
    case 'track_unsuperlike':
      return <StarIcon size={13} />;
    case 'track_dislike':
    case 'track_undislike':
      return <DislikeIcon size={13} />;
    case 'user_follow':
    case 'user_unfollow':
      return <UsersIcon size={13} />;
    case 'playlist_track_add':
      return <ListPlusIcon size={13} />;
    case 'playlist_create':
    case 'playlist_edit':
    case 'playlist_track_remove':
      return <ListMusicIcon size={13} />;
    case 'playlist_delete':
    case 'track_delete':
    case 'comment_delete':
      return <TrashIcon size={13} />;
    case 'comment_post':
      return <MessageCircleIcon size={13} />;
    default:
      return <ClockIcon size={13} />;
  }
}

function formatRelativeTime(iso: string, lang: string, justNow: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return '';
  const diffSec = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSec < 45) return justNow;
  const rtf = new Intl.RelativeTimeFormat(lang, { numeric: 'auto', style: 'short' });
  if (diffSec < 3600) return rtf.format(-Math.floor(diffSec / 60), 'minute');
  if (diffSec < 86400) return rtf.format(-Math.floor(diffSec / 3600), 'hour');
  return rtf.format(-Math.floor(diffSec / 86400), 'day');
}

function labelForItem(item: ActionHistoryItem, t: ReturnType<typeof useT>): string {
  const key = ACTION_KEYS[item.action];
  return key ? t(key) : item.action;
}

export const ActionHistoryButton = memo(function ActionHistoryButton() {
  const t = useT();
  const lang = useLang();
  const [open, setOpen] = useState(false);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const view = useSlice('ui.action_history', (s) => s);

  const toggle = useCallback(() => {
    setOpen((prev) => {
      const next = !prev;
      if (next) {
        void rpc('library.action_history_refresh', { limit: 50 }).catch(() => {});
      }
      return next;
    });
  }, []);

  const onClear = useCallback(() => {
    void rpc('library.action_history_clear').catch(() => {});
  }, []);

  const onMore = useCallback(() => {
    void rpc('library.action_history_more', { limit: 50 }).catch(() => {});
  }, []);

  const onOpenTarget = useCallback((urn: string | null | undefined) => {
    const path = routeForUrn(urn);
    if (!path) return;
    setOpen(false);
    navigate(path);
  }, []);

  if (!view?.signed_in) return null;

  const items = view.items;

  return (
    <>
      <button
        ref={btnRef}
        type="button"
        tabIndex={-1}
        className="shell-btn"
        data-ui="action-history-btn"
        aria-expanded={open}
        aria-label={t('actionHistory')}
        title={t('actionHistory')}
        onMouseDown={(e) => e.preventDefault()}
        onClick={(e) => {
          e.currentTarget.blur();
          toggle();
        }}
      >
        <ClockIcon size={15} />
      </button>

      <Menu
        open={open}
        anchorRef={btnRef}
        align="end"
        width={344}
        ariaLabel={t('actionHistory')}
        onClose={() => setOpen(false)}
      >
        <div className="sh-ah-pop" data-ui="action-history-popover">
          <div className="sh-ah-pop__head">
            <span className="sh-ah-pop__title">{t('actionHistory')}</span>
            {items.length > 0 && (
              <button type="button" className="sh-ah-pop__clear" onClick={onClear}>
                {t('actionHistoryClear')}
              </button>
            )}
          </div>

          {view.error && <div className="sh-ah-pop__empty">{t('actionHistoryError')}</div>}

          {!view.error && view.loading && items.length === 0 && (
            <div className="sh-ah-pop__empty">...</div>
          )}

          {!view.error && !view.loading && items.length === 0 && (
            <div className="sh-ah-pop__empty">{t('actionHistoryEmpty')}</div>
          )}

          {items.length > 0 && (
            <div className="sh-ah-list">
              {items.map((item) => {
                const primaryRoute = routeForUrn(item.target_urn);
                const secondaryRoute = routeForUrn(item.secondary_urn);
                const isPlaylistTrack =
                  item.action === 'playlist_track_add' || item.action === 'playlist_track_remove';
                const headline = isPlaylistTrack
                  ? item.secondary_title ||
                    item.secondary_urn ||
                    item.target_title ||
                    item.target_urn
                  : item.target_title || item.target_urn;
                const headlineUrn = isPlaylistTrack
                  ? item.secondary_urn || item.target_urn
                  : item.target_urn;
                const headlineRoute = isPlaylistTrack
                  ? secondaryRoute || primaryRoute
                  : primaryRoute;
                const contextTitle = isPlaylistTrack ? item.target_title : item.secondary_title;
                const contextUrn = isPlaylistTrack ? item.target_urn : item.secondary_urn;
                const contextRoute = isPlaylistTrack ? primaryRoute : secondaryRoute;
                const when = formatRelativeTime(item.created_at, lang, t('actionHistoryJustNow'));

                return (
                  <div key={item.id} className="sh-ah-row">
                    <span className="sh-ah-row__icon" aria-hidden="true">
                      {actionIcon(item.action)}
                    </span>
                    <div className="sh-ah-row__body">
                      <div className="sh-ah-row__top">
                        <span className="sh-ah-row__action">{labelForItem(item, t)}</span>
                        {when && <span className="sh-ah-row__time">{when}</span>}
                      </div>
                      {headline &&
                        (headlineRoute ? (
                          <button
                            type="button"
                            className="sh-ah-row__link"
                            onClick={() => onOpenTarget(headlineUrn)}
                          >
                            {headline}
                          </button>
                        ) : (
                          <span className="sh-ah-row__text">{headline}</span>
                        ))}
                      {contextTitle &&
                        (contextRoute ? (
                          <button
                            type="button"
                            className="sh-ah-row__sublink"
                            onClick={() => onOpenTarget(contextUrn)}
                          >
                            {contextTitle}
                          </button>
                        ) : (
                          <span className="sh-ah-row__subtext">{contextTitle}</span>
                        ))}
                    </div>
                  </div>
                );
              })}

              {view.has_more && (
                <button
                  type="button"
                  className="sh-ah-pop__more"
                  disabled={view.loading_more}
                  onClick={onMore}
                >
                  {t('actionHistoryLoadMore')}
                </button>
              )}
            </div>
          )}
        </div>
      </Menu>
    </>
  );
});
