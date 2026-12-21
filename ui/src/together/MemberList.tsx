import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { TogetherMemberItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { UserTagBadge } from '../tags/UserTagBadge';
import { Avatar, BanIcon, CheckIcon, CrownIcon, LoaderIcon, MicOffIcon, ShieldIcon } from '../ui';

const MUTE_MINUTES = [5, 15, 60] as const;

const MemberRow = memo(function MemberRow({
  member,
  menuOpen,
  onToggleMenu,
  onCloseMenu,
}: {
  member: TogetherMemberItem;
  menuOpen: boolean;
  onToggleMenu: (userId: string) => void;
  onCloseMenu: () => void;
}) {
  const t = useT();
  const [banArmed, setBanArmed] = useState(false);
  const actions = member.actions;

  const content = (
    <>
      <div className="tg-member__av">
        <Avatar
          src={member.avatar_url}
          alt={member.name}
          size={28}
          className={member.online ? undefined : 'tg-member__av--away'}
        />
        <span className={member.online ? 'tg-member__dot is-on' : 'tg-member__dot'} />
      </div>

      <div className="tg-member__info">
        <span className={member.online ? 'tg-member__name' : 'tg-member__name is-away'}>
          <StyledNick userId={member.user_id} name={member.name} compact />
        </span>
        <UserTagBadge userId={member.user_id} compact />
        {member.role === 'host' && (
          <span className="tg-chip tg-chip--host">
            <CrownIcon size={9} />
            {t('tgMemberHost')}
          </span>
        )}
        {member.role === 'moderator' && (
          <span className="tg-chip tg-chip--mod" title={t('tgMemberMod')}>
            <ShieldIcon size={10} />
          </span>
        )}
        {member.muted && <MicOffIcon size={11} className="tg-member__muted" />}
        {member.is_self && <span className="tg-chip tg-chip--you">{t('tgMemberYou')}</span>}
      </div>

      {!member.online ? (
        <span className="tg-member__state is-away">{t('tgMemberAway')}</span>
      ) : member.show_ready ? (
        member.ready ? (
          <span className="tg-member__state is-ready">
            <CheckIcon size={11} />
            {t('tgMemberReady')}
          </span>
        ) : (
          <span className="tg-member__state is-loading">
            <LoaderIcon size={11} className="tg-spin" />
            {t('tgMemberLoading')}
          </span>
        )
      ) : null}
    </>
  );

  return (
    <li className="tg-member-item">
      {actions ? (
        <button
          type="button"
          className="tg-member is-interactive"
          aria-expanded={menuOpen}
          onClick={() => {
            setBanArmed(false);
            onToggleMenu(member.user_id);
          }}
        >
          {content}
        </button>
      ) : (
        <div className="tg-member">{content}</div>
      )}

      {actions && menuOpen && (
        <div className="tg-member-menu" role="menu">
          {actions.mute &&
            (member.muted ? (
              <button
                type="button"
                role="menuitem"
                className="tg-member-menu__btn"
                onClick={() => {
                  onCloseMenu();
                  void rpc('rooms.mute', { user_id: member.user_id, seconds: 0 }).catch(() => {});
                }}
              >
                <MicOffIcon size={12} />
                <span>{t('tgMenuUnmute')}</span>
              </button>
            ) : (
              <div className="tg-member-menu__mute">
                <span className="tg-member-menu__label">{t('tgMenuMute')}</span>
                <div className="tg-member-menu__mins">
                  {MUTE_MINUTES.map((mins) => (
                    <button
                      key={mins}
                      type="button"
                      role="menuitem"
                      className="tg-member-menu__pill"
                      onClick={() => {
                        onCloseMenu();
                        void rpc('rooms.mute', {
                          user_id: member.user_id,
                          seconds: mins * 60,
                        }).catch(() => {});
                      }}
                    >
                      {t('tgMenuMinutes', { value: mins })}
                    </button>
                  ))}
                </div>
              </div>
            ))}

          {actions.moderator && (
            <button
              type="button"
              role="menuitem"
              disabled={actions.moderators_full}
              className="tg-member-menu__btn"
              onClick={() => {
                onCloseMenu();
                void rpc('rooms.set_moderator', {
                  user_id: member.user_id,
                  on: actions.moderator === 'add',
                }).catch(() => {});
              }}
            >
              <ShieldIcon size={12} />
              <span>
                {t(
                  actions.moderators_full
                    ? 'tgMenuModsFull'
                    : actions.moderator === 'add'
                      ? 'tgMenuMakeMod'
                      : 'tgMenuDropMod',
                )}
              </span>
            </button>
          )}

          {actions.kick && (
            <button
              type="button"
              role="menuitem"
              className="tg-member-menu__btn"
              onClick={() => {
                onCloseMenu();
                void rpc('rooms.kick', { user_id: member.user_id }).catch(() => {});
              }}
            >
              <span>{t('tgMenuKick')}</span>
            </button>
          )}

          {actions.ban && (
            <button
              type="button"
              role="menuitem"
              className="tg-member-menu__btn is-danger"
              onClick={() => {
                if (!banArmed) {
                  setBanArmed(true);
                  return;
                }
                onCloseMenu();
                void rpc('rooms.ban', { user_id: member.user_id }).catch(() => {});
              }}
            >
              <BanIcon size={12} />
              <span>{t(banArmed ? 'tgMenuBanConfirm' : 'tgMenuBan')}</span>
            </button>
          )}
        </div>
      )}
    </li>
  );
});

export const MemberList = memo(function MemberList() {
  const t = useT();
  const total = useSlice('ui.together_members', (s) => s?.total ?? 0);
  const capacity = useSlice('ui.together_members', (s) => s?.capacity ?? 10);
  const items = useSlice('ui.together_members', (s) => s?.items);
  const [openMenuId, setOpenMenuId] = useState<string | null>(null);

  const toggleMenu = useCallback((userId: string) => {
    setOpenMenuId((cur) => (cur === userId ? null : userId));
  }, []);

  const closeMenu = useCallback(() => setOpenMenuId(null), []);
  const members = items ?? [];

  return (
    <div className="tg-members-wrap">
      <div className="tg-members-head">
        <p className="tg-section-label">
          {t(total === 1 ? 'tgListenersOne' : 'tgListenersOther', { count: total })}
        </p>
        <span className="tg-members-cap" data-ui="room-capacity">
          {total}/{capacity}
        </span>
      </div>
      <ul className="tg-members">
        {members.map((member) => (
          <MemberRow
            key={member.user_id}
            member={member}
            menuOpen={openMenuId === member.user_id}
            onToggleMenu={toggleMenu}
            onCloseMenu={closeMenu}
          />
        ))}
      </ul>
    </div>
  );
});
