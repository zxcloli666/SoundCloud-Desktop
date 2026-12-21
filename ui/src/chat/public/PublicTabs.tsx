import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatMember } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { Avatar, ClockIcon, PlusIcon, RefreshIcon } from '../../ui';
import { StaffMark } from '../ConversationAvatar';
import { formatRowTime, openUserProfile } from '../format';
import { formatPublicLogText, formatSlowLabel } from '../threadFormat';
import { ShieldOffIcon } from '../threadIcons';

export const SlowModeChip = memo(function SlowModeChip({ seconds }: { seconds: number }) {
  const t = useT();
  if (seconds <= 0) return null;
  return (
    <span title={t('chPubSlowTitle')} data-ui="chat-public-slow" className="ch-slow-chip">
      <ClockIcon size={10} />
      <span>{formatSlowLabel(seconds, t)}</span>
    </span>
  );
});

export const SlowModePicker = memo(function SlowModePicker({
  seconds,
  options,
}: {
  seconds: number;
  options: readonly number[];
}) {
  const t = useT();
  const pick = (sec: number) => {
    void rpc('ui.chat_public_quick_moderate', {
      user_id: '',
      name: '',
      action: { kind: 'slow_mode', seconds: sec },
    }).catch(() => {});
  };

  return (
    <div className="ch-info__sec">
      <div className="ch-info__sec-head">
        <ClockIcon size={14} />
        <span>{t('chPubSlowTitle')}</span>
      </div>
      <div className="ch-info__chips">
        {options.map((sec) => (
          <button
            key={sec}
            type="button"
            onClick={() => pick(sec)}
            className={seconds === sec ? 'ch-info__chip is-active' : 'ch-info__chip'}
          >
            {formatSlowLabel(sec, t)}
          </button>
        ))}
      </div>
    </div>
  );
});

const StaffRow = memo(function StaffRow({
  member,
  canDemote,
}: {
  member: ChatMember;
  canDemote: boolean;
}) {
  const t = useT();
  const user = useSlice(`chat_user:${member.user_id}`, (u) => u);
  const name = user?.name || member.user_id;

  const demote = () => {
    void rpc('ui.chat_public_quick_moderate', {
      user_id: member.user_id,
      name,
      action: { kind: 'moderator', on: false },
    }).catch(() => {});
  };

  return (
    <div className="ch-mem-row">
      <button
        type="button"
        onClick={() => openUserProfile(member.user_id)}
        className="ch-mem-row__main"
      >
        <Avatar src={user?.avatar ?? null} alt={name} size={34} />
        <div className="ch-mem-row__copy">
          <div className="ch-mem-row__name">
            <StyledNick userId={member.user_id} name={name} compact />
            <StaffMark role={member.role} size={12} />
            <UserTagBadge userId={member.user_id} compact />
          </div>
          <span className="ch-mem-row__role">
            {member.role === 'owner' ? t('chPubRoleOwner') : t('chPubRoleMod')}
          </span>
        </div>
      </button>
      {canDemote && member.role === 'admin' && (
        <button
          type="button"
          title={t('chPubMenuDropMod')}
          aria-label={t('chPubMenuDropMod')}
          onClick={demote}
          className="ch-icon-round"
        >
          <ShieldOffIcon size={14} />
        </button>
      )}
    </div>
  );
});

export const StaffTab = memo(function StaffTab({
  convId,
  isOwner,
}: {
  convId: string;
  isOwner: boolean;
}) {
  const t = useT();
  const members = useSlice(`chat_members:${convId}`, (m) => m);
  const staff = (members?.list ?? []).filter(
    (m) => m.state === 'active' && (m.role === 'owner' || m.role === 'admin'),
  );

  return (
    <div data-ui="chat-public-staff" className="ch-info__tab-body">
      {isOwner && (
        <button
          type="button"
          onClick={() =>
            void rpc('ui.chat_add_members_open', { conv: convId, mode: 'moderator' }).catch(
              () => {},
            )
          }
          className="ch-info__add-btn"
        >
          <PlusIcon size={14} />
          <span>{t('chPubStaffAdd')}</span>
        </button>
      )}
      {staff.length === 0 ? (
        <div className="ch-info__empty">{t('chPubStaffEmpty')}</div>
      ) : (
        staff.map((m) => <StaffRow key={m.user_id} member={m} canDemote={isOwner} />)
      )}
    </div>
  );
});

export const LogTab = memo(function LogTab() {
  const t = useT();
  const lang = useLang();
  const log = useSlice('ui.chat_public_log', (v) => v);

  if (!log) return null;

  if (log.failed && log.entries.length === 0) {
    return (
      <div className="ch-info__empty">
        <p>{t('chPubLogFailed')}</p>
        <button
          type="button"
          onClick={() => void rpc('ui.chat_public_log_open').catch(() => {})}
          className="ch-btn ch-btn--ghost"
        >
          <RefreshIcon size={13} />
          <span>{t('chThRetry')}</span>
        </button>
      </div>
    );
  }

  if (!log.loading && log.entries.length === 0) {
    return <div className="ch-info__empty">{t('chPubLogEmpty')}</div>;
  }

  return (
    <div data-ui="chat-public-log" className="ch-info__tab-body">
      {log.entries.map((row) => (
        <div key={row.entry.id} className="ch-log-row">
          <div className="ch-log-row__copy">
            <span className="ch-log-row__text">{formatPublicLogText(row, t, lang)}</span>
            {row.entry.reason && <span className="ch-log-row__reason">{row.entry.reason}</span>}
            <span className="ch-log-row__time">{formatRowTime(row.date, lang)}</span>
          </div>
          {row.can_lift && row.entry.user && (
            <button
              type="button"
              disabled={row.busy}
              onClick={() =>
                void rpc('ui.chat_public_log_lift', {
                  entry_id: row.entry.id,
                  user_id: row.entry.user!.id,
                  name: row.entry.user!.name,
                  action: row.entry.action,
                }).catch(() => {})
              }
              className="ch-btn ch-btn--ghost ch-log-row__lift"
            >
              {row.entry.action === 'ban' ? t('chPubMenuUnban') : t('chPubMenuUnmute')}
            </button>
          )}
        </div>
      ))}
      {log.has_more && (
        <button
          type="button"
          disabled={log.loading}
          onClick={() => void rpc('ui.chat_public_log_more').catch(() => {})}
          className="ch-btn ch-btn--ghost ch-info__more"
        >
          {t('chPubLogMore')}
        </button>
      )}
    </div>
  );
});
