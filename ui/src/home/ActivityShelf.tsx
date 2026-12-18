import { memo } from 'react';
import { rpc, useSlice } from '../core';
import type { HomeActivityItem } from '../core/gen/rpc';
import { StyledNick } from '../nick/StyledNick';
import { navigate } from '../router';
import { UserTagBadge } from '../tags/UserTagBadge';
import { EyeIcon, EyeOffIcon, PlayIcon, RefreshIcon, SafeImg, UsersIcon } from '../ui';
import './activity.css';

const EMPTY_ITEMS: ReadonlyArray<HomeActivityItem> = [];

export const ActivityShelf = memo(function ActivityShelf() {
  const items = useSlice('ui.home_activity', (a) => a?.items ?? EMPTY_ITEMS);
  const shareActivity = useSlice('settings.desktop', (s) => s?.shareListeningActivity ?? true);

  const openRooms = () => {
    void rpc('ui.together_set_open', { open: true, view: 'openRooms' }).catch(() => {});
  };

  const refresh = () => {
    void rpc('ui.home_refresh_activity').catch(() => {});
  };

  const toggleShareActivity = () => {
    void rpc('settings.desktop_patch', { shareListeningActivity: !shareActivity })
      .then(() => rpc('ui.home_refresh_activity'))
      .catch(() => {});
  };

  return (
    <section className="hm-act" data-ui="home-activity">
      <div className="hm-act__head">
        <div className="hm-act__title-wrap">
          <span className="hm-act__live-dot" aria-hidden="true" />
          <h2 className="hm-act__title">Сейчас слушают</h2>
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
        <div className="hm-act__rail">
          {items.map((item) => {
            const isRoom = Boolean(item.roomHostId);
            return (
              <article
                key={`${item.userUrn}:${item.trackUrn}`}
                className={isRoom ? 'hm-act-card is-room' : 'hm-act-card'}
              >
                <div className="hm-act-card__user">
                  <button
                    type="button"
                    className={
                      item.hasStar ? 'hm-act-card__avatar-btn is-star' : 'hm-act-card__avatar-btn'
                    }
                    onClick={() => navigate(`/user/${item.userUrn}`)}
                  >
                    {item.avatarUrl && <SafeImg src={item.avatarUrl} alt="" />}
                  </button>
                  <div className="hm-act-card__user-meta">
                    <button
                      type="button"
                      className="hm-act-card__username"
                      onClick={() => navigate(`/user/${item.userUrn}`)}
                    >
                      <StyledNick userId={item.userUrn} name={item.username} compact />
                    </button>
                    <UserTagBadge userId={item.userUrn} tag={item.tag} compact />
                  </div>
                </div>

                <div className="hm-act-card__track">
                  <SafeImg
                    src={item.artworkUrl}
                    alt=""
                    className="hm-act-card__cover"
                    fallback={<div className="hm-act-card__cover" />}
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
                        Комната · {item.roomListeners ?? 1}/{item.roomMaxListeners ?? 10}
                      </span>
                    </span>
                  ) : (
                    <span className="hm-act-card__badge">LIVE</span>
                  )}

                  {isRoom && item.roomHostId ? (
                    <button
                      type="button"
                      className="hm-act-card__cta"
                      onClick={() =>
                        void rpc('rooms.join_open', { hostId: item.roomHostId! }).catch(() => {})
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
                        void rpc('ui.home_play_activity', { trackUrn: item.trackUrn }).catch(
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
