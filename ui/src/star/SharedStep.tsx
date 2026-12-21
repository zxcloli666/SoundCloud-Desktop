import { memo, useState } from 'react';
import { rpc, useSlice } from '../core';
import type { PaySharedMember } from '../core/gen/rpc';
import { ProfileScope } from '../core/profile';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { Avatar, PlusIcon, RefreshIcon, TrashIcon, UsersIcon } from '../ui';
import { passDate, tierLabelKey } from './format';
import { StarBtn, StarRow, StarTitle } from './StarPrimitives';
import { CodeChip, CopyBtn, SeatDots } from './StarWidgets';

const FreeSeat = memo(function FreeSeat() {
  const t = useT();
  return (
    <StarRow
      data-ui="star-seat"
      icon={
        <span className="sp-free-seat-icon">
          <PlusIcon size={15} />
        </span>
      }
      title={<span className="sp-free-seat-title">{t('spSharedSeatFree')}</span>}
    />
  );
});

const SeatRow = memo(function SeatRow({
  member,
  busy,
}: {
  member: PaySharedMember;
  busy: boolean;
}) {
  const t = useT();
  const user = useSlice('ui.star_users', (u) => u?.users[member.sc_user_id] ?? null);
  const [asking, setAsking] = useState(false);
  const lockedUntil = member.removable_at * 1000 > Date.now() ? member.removable_at : 0;

  return (
    <StarRow
      data-ui="star-seat"
      icon={<Avatar src={user?.avatar_url} alt={user?.username ?? member.sc_user_id} size={36} />}
      title={
        user?.username ? (
          <StyledNick userId={member.sc_user_id} name={user.username} compact />
        ) : (
          <span className="sp-user-skel" />
        )
      }
      tone={asking ? 'bad' : 'plain'}
      sub={
        asking
          ? t('spSharedSeatRemoveAsk')
          : lockedUntil
            ? t('spSharedSeatLocked', { date: passDate(lockedUntil) })
            : t('spSharedSeatJoined', { date: passDate(member.joined_at) })
      }
    >
      {asking ? (
        <>
          <StarBtn size="sm" tone="quiet" onClick={() => setAsking(false)}>
            {t('spSharedSeatRemoveNo')}
          </StarBtn>
          <StarBtn
            size="sm"
            tone="bad"
            disabled={busy}
            onClick={() => {
              setAsking(false);
              void rpc('pay.shared_remove', { member: member.sc_user_id }).catch(() => {});
            }}
          >
            {t('spSharedSeatRemoveYes')}
          </StarBtn>
        </>
      ) : (
        <button
          type="button"
          disabled={Boolean(lockedUntil) || busy}
          onClick={() => setAsking(true)}
          aria-label={t('spSharedSeatRemove')}
          title={t('spSharedSeatRemove')}
          className="sp-trash-btn"
        >
          <TrashIcon size={15} />
        </button>
      )}
    </StarRow>
  );
});

export const SharedStep = memo(function SharedStep() {
  const t = useT();
  const loading = useSlice('pay.shared', (s) => Boolean(s?.loading && !s.loaded));
  const hasError = useSlice('pay.shared', (s) => Boolean(s?.error && !s.loaded));
  const owner = useSlice('pay.shared', (s) => s?.owner ?? null);
  const busy = useSlice('pay.shared', (s) => s?.busy ?? false);

  if (loading) {
    return (
      <div className="sp-gift-list" aria-busy="true">
        {[0, 1, 2].map((i) => (
          <div key={i} className="sp-seat-skel" />
        ))}
      </div>
    );
  }

  if (hasError) {
    return (
      <div className="sp-shared-err">
        <p className="sp-error-text">{t('spLoadError')}</p>
        <StarBtn onClick={() => void rpc('pay.refresh_shared').catch(() => {})}>
          {t('spRetry')}
        </StarBtn>
      </div>
    );
  }

  if (!owner) {
    return (
      <ProfileScope id="star-seats">
        <div data-ui="star-shared" data-state="empty">
          <StarTitle sub={t('spSharedEmptyText')}>{t('spSharedEmptyTitle')}</StarTitle>
          <StarBtn
            tone="primary"
            onClick={() => void rpc('pay.set_step', { step: 'overview' }).catch(() => {})}
          >
            <UsersIcon size={15} />
            {t('spSharedEmptyCta')}
          </StarBtn>
        </div>
      </ProfileScope>
    );
  }

  const free = Math.max(0, owner.seats - owner.members.length);

  return (
    <ProfileScope id="star-seats">
      <div data-ui="star-shared">
        <div className="sp-shared-head">
          <div>
            <h2 className="sp-title">{t(tierLabelKey(owner.tier))}</h2>
            <p className="sp-subtitle sp-tabular">
              {t('spSharedUntil', { date: passDate(owner.ends_at) })} ·{' '}
              {t('spSharedSeatsOf', { used: owner.members.length, seats: owner.seats })}
            </p>
          </div>
          <SeatDots used={owner.members.length} total={owner.seats} />
        </div>

        <div className="sp-label sp-label--inline">{t('spSharedInviteTitle')}</div>
        <div className="sp-shared-invite">
          <CodeChip code={owner.invite_code} />
          <CopyBtn
            text={t('spSharedInviteShareText', {
              tier: t(tierLabelKey(owner.tier)),
              code: owner.invite_code,
            })}
            label={t('spSharedInviteCopy')}
          />
          <StarBtn
            tone="quiet"
            disabled={busy}
            onClick={() => void rpc('pay.shared_regenerate_invite').catch(() => {})}
          >
            <RefreshIcon size={13} />
            {t('spSharedInviteRegenerate')}
          </StarBtn>
        </div>

        <div className="sp-seat-list">
          {owner.members.map((member) => (
            <SeatRow key={member.sc_user_id} member={member} busy={busy} />
          ))}
          {Array.from({ length: free }, (_, i) => (
            <FreeSeat key={i} />
          ))}
        </div>
      </div>
    </ProfileScope>
  );
});
