import { memo, useState } from 'react';
import { rpc, useCapabilities } from '../../core';
import type { ChatRoomMemberPuckView, RoomStarState } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { navigate } from '../../router';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { Avatar, BanIcon, MicOffIcon, StarIcon, UserIcon } from '../../ui';
import { openUserProfile } from '../format';
import { ShieldCheckIcon, ShieldOffIcon, UserMinusIcon } from '../threadIcons';

const MUTE_MINUTES = [5, 15, 60] as const;

export const MemberMenu = memo(function MemberMenu({
  member,
  starState,
  starModsMax,
  onDone,
}: {
  member: ChatRoomMemberPuckView;
  starState: RoomStarState;
  starModsMax: number;
  onDone: () => void;
}) {
  const t = useT();
  const caps = useCapabilities();
  const [banArmed, setBanArmed] = useState(false);
  const actions = member.actions;
  if (!actions) return null;

  const locked = Boolean(actions.moderator && actions.moderators_full && starState !== 'star');
  const moreMods = locked && starState === 'free' && caps.payments;
  const soon = locked && starState === 'soon' && caps.payments;

  return (
    <div role="menu" className="ch-rm-mmenu">
      <div className="ch-rm-mmenu__head">
        <Avatar src={member.avatar_url} alt="" size={28} />
        <span className="ch-rm-mmenu__name">
          <StyledNick userId={member.user_id} name={member.name} compact />
        </span>
        <UserTagBadge userId={member.user_id} compact />
      </div>
      <div className="ch-rm-mmenu__sep" />

      <button
        type="button"
        role="menuitem"
        className="ch-rm-mmenu__item"
        onClick={() => {
          onDone();
          openUserProfile(member.user_id);
        }}
      >
        <UserIcon size={14} />
        <span>{t('chProfile')}</span>
      </button>

      {actions.mute &&
        (member.muted ? (
          <button
            type="button"
            role="menuitem"
            className="ch-rm-mmenu__item"
            onClick={() => {
              onDone();
              void rpc('ui.chat_room_member_mute', {
                user_id: member.user_id,
                seconds: 0,
              }).catch(() => {});
            }}
          >
            <MicOffIcon size={14} />
            <span>{t('chRmMenuUnmute')}</span>
          </button>
        ) : (
          <div className="ch-rm-mmenu__mute">
            <div className="ch-rm-mmenu__mute-head">
              <MicOffIcon size={14} />
              <span>{t('chRmMenuMute')}</span>
            </div>
            <div className="ch-rm-mmenu__mins">
              {MUTE_MINUTES.map((mins) => (
                <button
                  key={mins}
                  type="button"
                  role="menuitem"
                  className="ch-rm-mmenu__pill"
                  onClick={() => {
                    onDone();
                    void rpc('ui.chat_room_member_mute', {
                      user_id: member.user_id,
                      seconds: mins * 60,
                    }).catch(() => {});
                  }}
                >
                  {t('chRmMenuMinutes', { value: mins })}
                </button>
              ))}
            </div>
          </div>
        ))}

      {moreMods && (
        <button
          type="button"
          role="menuitem"
          className="ch-rm-mmenu__item"
          onClick={() => {
            onDone();
            navigate('/star');
          }}
        >
          <span className="ch-bg-accent">
            <StarIcon size={14} filled />
          </span>
          <span>{t('chRmPerksMoreMods', { value: starModsMax })}</span>
        </button>
      )}

      {soon && (
        <button type="button" role="menuitem" disabled className="ch-rm-mmenu__item">
          <span className="ch-bg-accent">
            <StarIcon size={14} filled />
          </span>
          <span>{t('chRmPerksStarSoon')}</span>
        </button>
      )}

      {actions.moderator && !locked && (
        <button
          type="button"
          role="menuitem"
          disabled={actions.moderators_full}
          className="ch-rm-mmenu__item"
          onClick={() => {
            onDone();
            void rpc('ui.chat_room_member_mod', {
              user_id: member.user_id,
              on: actions.moderator === 'add',
            }).catch(() => {});
          }}
        >
          {actions.moderator === 'add' ? (
            <ShieldCheckIcon size={14} />
          ) : (
            <ShieldOffIcon size={14} />
          )}
          <span>
            {t(
              actions.moderators_full
                ? 'chRmMenuModeratorsFull'
                : actions.moderator === 'add'
                  ? 'chRmMenuMakeModerator'
                  : 'chRmMenuDropModerator',
            )}
          </span>
        </button>
      )}

      {(actions.kick || actions.ban) && <div className="ch-rm-mmenu__sep" />}

      {actions.kick && (
        <button
          type="button"
          role="menuitem"
          className="ch-rm-mmenu__item"
          onClick={() => {
            onDone();
            void rpc('ui.chat_room_member_kick', { user_id: member.user_id }).catch(() => {});
          }}
        >
          <UserMinusIcon size={14} />
          <span>{t('chRmMenuKick')}</span>
        </button>
      )}

      {actions.ban && (
        <button
          type="button"
          role="menuitem"
          className="ch-rm-mmenu__item is-danger"
          onClick={() => {
            if (!banArmed) {
              setBanArmed(true);
              return;
            }
            onDone();
            void rpc('ui.chat_room_member_ban', { user_id: member.user_id }).catch(() => {});
          }}
        >
          <BanIcon size={14} />
          <span>{t(banArmed ? 'chRmMenuBanConfirm' : 'chRmMenuBan')}</span>
        </button>
      )}
    </div>
  );
});
