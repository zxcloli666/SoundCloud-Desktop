import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatMember } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { Avatar, PlusIcon } from '../../ui';
import { openUserProfile } from '../format';
import { ShieldCheckIcon, ShieldOffIcon, UserMinusIcon } from '../threadIcons';

const MemberRow = memo(function MemberRow({
  convId,
  member,
  isMe,
  canManage,
  myRole,
}: {
  convId: string;
  member: ChatMember;
  isMe: boolean;
  canManage: boolean;
  myRole: string;
}) {
  const t = useT();
  const user = useSlice(`chat_user:${member.userId}`, (u) => u);
  const name = user?.name || member.userId;
  const canEditRole = canManage && !isMe && myRole === 'owner' && member.role !== 'owner';
  const canKick =
    canManage &&
    !isMe &&
    member.role !== 'owner' &&
    (myRole === 'owner' || member.role === 'member');

  const toggleAdmin = () => {
    const next = member.role === 'admin' ? 'member' : 'admin';
    void rpc('ui.chat_member_role', {
      conv: convId,
      userId: member.userId,
      role: next,
    }).catch(() => {});
  };

  const remove = () => {
    void rpc('ui.chat_member_remove', {
      conv: convId,
      userId: member.userId,
    }).catch(() => {});
  };

  const badge =
    member.role === 'owner'
      ? t('chThInfoOwner')
      : member.role === 'admin'
        ? t('chThInfoAdmin')
        : isMe
          ? t('chThInfoYou')
          : null;

  return (
    <div className="ch-mem-row">
      <button
        type="button"
        onClick={() => openUserProfile(member.userId)}
        className="ch-mem-row__main"
      >
        <Avatar src={user?.avatar ?? null} alt={name} size={34} />
        <div className="ch-mem-row__copy">
          <div className="ch-mem-row__name">
            <StyledNick userId={member.userId} name={name} compact />
            <UserTagBadge userId={member.userId} compact />
          </div>
          {badge && <span className="ch-mem-row__role">{badge}</span>}
        </div>
      </button>
      <div className="ch-mem-row__acts">
        {canEditRole && (
          <button
            type="button"
            title={member.role === 'admin' ? t('chThInfoRemoveAdmin') : t('chThInfoMakeAdmin')}
            aria-label={member.role === 'admin' ? t('chThInfoRemoveAdmin') : t('chThInfoMakeAdmin')}
            onClick={toggleAdmin}
            className="ch-icon-round"
          >
            {member.role === 'admin' ? <ShieldOffIcon size={14} /> : <ShieldCheckIcon size={14} />}
          </button>
        )}
        {canKick && (
          <button
            type="button"
            title={t('chThInfoRemoveMember')}
            aria-label={t('chThInfoRemoveMember')}
            onClick={remove}
            className="ch-icon-round ch-icon-round--danger"
          >
            <UserMinusIcon size={14} />
          </button>
        )}
      </div>
    </div>
  );
});

export const MembersTab = memo(function MembersTab({
  convId,
  myRole,
}: {
  convId: string;
  myRole: string;
}) {
  const t = useT();
  const meId = useSlice('auth.session', (a) => a?.user?.urn?.split(':').pop() ?? '');
  const members = useSlice(`chat_members:${convId}`, (m) => m);
  const active = (members?.list ?? []).filter((m) => m.state === 'active');

  return (
    <div className="ch-info__tab-body">
      {members?.canInvite && (
        <button
          type="button"
          onClick={() =>
            void rpc('ui.chat_add_members_open', { conv: convId, mode: 'members' }).catch(() => {})
          }
          className="ch-info__add-btn"
        >
          <PlusIcon size={14} />
          <span>{t('chThInfoAddMembers')}</span>
        </button>
      )}
      {active.map((m) => (
        <MemberRow
          key={m.userId}
          convId={convId}
          member={m}
          isMe={Boolean(meId && m.userId === meId)}
          canManage={Boolean(members?.canManage)}
          myRole={myRole}
        />
      ))}
    </div>
  );
});
