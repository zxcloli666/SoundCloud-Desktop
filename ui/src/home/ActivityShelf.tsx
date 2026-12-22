import { memo, useRef, type WheelEvent } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeActivityItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { UserTagBadge } from '../tags/UserTagBadge';
import {
  Avatar,
  EyeIcon,
  EyeOffIcon,
  imageProxyUrl,
  MusicNoteIcon,
  PlayIcon,
  RefreshIcon,
  SafeImg,
  UsersIcon,
} from '../ui';
import './activity.css';

const EMPTY_ITEMS: ReadonlyArray<HomeActivityItem> = [];

export const ActivityShelf = memo(function ActivityShelf() {
  const t = useT();
  const items = useSlice('ui.home_activity', (a) => a?.items ?? EMPTY_ITEMS);
  const shareActivity = useSlice('settings.desktop', (s) => s?.share_listening_activity ?? true);

  const openRooms = () => {
    void rpc('ui.together_set_open', { open: true, view: 'open_rooms' }).catch(() => {});
  };

  const refresh = () => {
    void rpc('ui.home_refresh_activity').catch(() => {});
  };

  const toggleShareActivity = () => {
    void rpc('settings.desktop_patch', { share_listening_activity: !shareActivity })
      .then(() => rpc('ui.home_refresh_activity'))
      .catch(() => {});
  };

  const railRef = useRef<HTMLDivElement | null>(null);

  const onRailWheel = (e: WheelEvent<HTMLDivElement>) => {
    const el = railRef.current;
    if (!el || el.scrollWidth <= el.clientWidth) return;
    if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
      el.scrollLeft += e.deltaY;
    }
  };

  return (
    <section className="hm-act" data-ui="home-activity">
      <div className="hm-act__head">
        <div className="hm-act__title-wrap">
          <span className="hm-act__live-dot" aria-hidden="true" />
          <h2 className="hm-act__title">{t('apHomeActivity')}</h2>
        </div>
        <div className="hm-act__actions">
          <button
            type="button"
            className="hm-act__pill-btn"
            aria-pressed={!shareActivity}
            title={
              shareActivity ? 'Скрыть мою активность из ленты' : 'Показывать мою активность в ленте'
            }
            onClick={toggleShareActivity}
          >
            {shareActivity ? <EyeIcon size={13} /> : <EyeOffIcon size={13} />}
            <span>{shareActivity ? 'Видят все' : 'Скрыт'}</span>
          </button>
          <button type="button" className="hm-act__pill-btn" onClick={openRooms}>
            <UsersIcon size={13} />
            <span>Комнаты</span>
          </button>
          <button
            type="button"
            className="hm-act__pill-btn"
            aria-label="Обновить активность"
            onClick={refresh}
          >
            <RefreshIcon size={13} />
          </button>
        </div>
      </div>

      {items.length === 0 ? (
        <div className="hm-act__empty">
          <span>Пока никто не в эфире. Включи трек или открой комнату, чтобы слушать вместе.</span>
          <button type="button" className="hm-act__pill-btn" onClick={openRooms}>
            <UsersIcon size={13} />
            <span>Открыть комнаты</span>
          </button>
        </div>
      ) : (
        <div ref={railRef} className="hm-act__rail" onWheel={onRailWheel}>
          {items.map((item) => {
            const isRoom = Boolean(item.room_host_id);
            const coverSrc = imageProxyUrl(item.artwork_url, 't200x200');
            const userRoute = `/user/${encodeURIComponent(item.user_urn)}`;
            return (
              <article
                key={`${item.user_urn}:${item.track_urn}`}
                className={isRoom ? 'hm-act-card is-room' : 'hm-act-card'}
              >
                <div className="hm-act-card__user">
                  <button
                    type="button"
                    className={
                      item.has_star ? 'hm-act-card__avatar-btn is-star' : 'hm-act-card__avatar-btn'
                    }
                    onClick={() => navigate(userRoute)}
                  >
                    <Avatar src={item.avatar_url} alt={item.username} size={28} />
                  </button>
                  <div className="hm-act-card__user-meta">
                    <button
                      type="button"
                      className="hm-act-card__username"
                      onClick={() => navigate(userRoute)}
                    >
                      <StyledNick userId={item.user_urn} name={item.username} compact />
                    </button>
                    <UserTagBadge userId={item.user_urn} tag={item.tag} compact />
                  </div>
                </div>

                <div className="hm-act-card__track">
                  <SafeImg
                    src={coverSrc}
                    alt=""
                    className="hm-act-card__cover"
                    fallback={
                      <div className="hm-act-card__cover hm-act-card__cover--empty">
                        <MusicNoteIcon size={18} />
                      </div>
                    }
                  />
                  <div className="hm-act-card__track-meta">
                    <div className="hm-act-card__track-title">{item.title}</div>
                    <div className="hm-act-card__track-artist">{item.artist}</div>
                  </div>
                </div>

                <div className="hm-act-card__foot">
                  {isRoom ? (
                    <span className="hm-act-card__badge is-room">
                      <UsersIcon size={11} />
                      <span>
                        Комната · {item.room_listeners ?? 1}/{item.room_max_listeners ?? 10}
                      </span>
                    </span>
                  ) : (
                    <span className="hm-act-card__badge">LIVE</span>
                  )}

                  {isRoom && item.room_host_id ? (
                    <button
                      type="button"
                      className="hm-act-card__cta"
                      onClick={() =>
                        void rpc('rooms.join_open', { host_id: item.room_host_id! }).catch(() => {})
                      }
                    >
                      <UsersIcon size={12} />
                      <span>Залететь</span>
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="hm-act-card__cta"
                      onClick={() =>
                        void rpc('ui.home_play_activity', { track_urn: item.track_urn }).catch(
                          () => {},
                        )
                      }
                    >
                      <PlayIcon size={12} />
                      <span>Слушать</span>
                    </button>
                  )}
                </div>
              </article>
            );
          })}
        </div>
      )}
    </section>
  );
});
