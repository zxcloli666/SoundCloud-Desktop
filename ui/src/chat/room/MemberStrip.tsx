import { memo, type ReactNode, useState } from 'react';
import { useSlice } from '../../core';
import type { ChatRoomMemberPuckView, RoomStarState } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { Avatar, CrownIcon, MicOffIcon, ShieldIcon, StarIcon } from '../../ui';
import { openUserProfile } from '../format';
import { MemberMenu } from './MemberMenu';
import { RoomPopover } from './RoomPopover';

const MemberPuck = memo(function MemberPuck({
  member,
  onClick,
}: {
  member: ChatRoomMemberPuckView;
  onClick: () => void;
}) {
  const t = useT();
  const label = member.star ? `${member.name}, ${t('chRmPerksStarHost')}` : member.name;

  return (
    <button type="button" title={label} aria-label={label} onClick={onClick} className="ch-rm-puck">
      <span className={member.is_self ? 'ch-rm-puck__av is-self' : 'ch-rm-puck__av'}>
        <Avatar
          src={member.avatar_url}
          alt=""
          size={36}
          className={member.online ? undefined : 'ch-rm-puck__away'}
        />
        {member.role === 'host' && (
          <span className="ch-rm-badge is-host">
            <CrownIcon size={9} />
          </span>
        )}
        {member.role === 'moderator' && (
          <span className="ch-rm-badge is-mod">
            <ShieldIcon size={9} />
          </span>
        )}
        {member.muted && (
          <span className="ch-rm-badge is-muted">
            <MicOffIcon size={9} />
          </span>
        )}
        {member.star && (
          <span className="ch-rm-badge is-star">
            <StarIcon size={9} filled />
          </span>
        )}
      </span>
      <span className={member.online ? 'ch-rm-puck__name' : 'ch-rm-puck__name is-away'}>
        <StyledNick userId={member.user_id} name={member.name} compact />
      </span>
    </button>
  );
});

const MemberSlot = memo(function MemberSlot({
  member,
  starState,
  starModsMax,
}: {
  member: ChatRoomMemberPuckView;
  starState: RoomStarState;
  starModsMax: number;
}) {
  const [open, setOpen] = useState(false);

  if (!member.actions) {
    return <MemberPuck member={member} onClick={() => openUserProfile(member.user_id)} />;
  }

  return (
    <RoomPopover
      open={open}
      onOpenChange={setOpen}
      width={268}
      trigger={<MemberPuck member={member} onClick={() => setOpen((v) => !v)} />}
    >
      <MemberMenu
        member={member}
        starState={starState}
        starModsMax={starModsMax}
        onDone={() => setOpen(false)}
      />
    </RoomPopover>
  );
});

const MemberStripInner = memo(function MemberStripInner({ trailing }: { trailing?: ReactNode }) {
  const items = useSlice('ui.chat_room_members', (m) => m?.items);
  const starState = useSlice('ui.chat_room_members', (m) => m?.star_state ?? 'free');
  const starModsMax = useSlice('ui.chat_room_members', (m) => m?.star_mods_max ?? 8);
  const list = items ?? [];

  return (
    <div className="ch-rm-strip">
      {list.map((member) => (
        <MemberSlot
          key={member.user_id}
          member={member}
          starState={starState}
          starModsMax={starModsMax}
        />
      ))}
      {trailing}
    </div>
  );
});

export const MemberStrip = memo(function MemberStrip({ trailing }: { trailing?: ReactNode }) {
  return (
    <ProfileScope id="chat-room-members">
      <MemberStripInner trailing={trailing} />
    </ProfileScope>
  );
});
