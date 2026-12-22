import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatInfoTab, Invite } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { BellOffIcon, CloseIcon, CopyIcon, LinkIcon, Switch, TimerIcon, TrashIcon } from '../../ui';
import { BackdropRow } from '../backdrop/BackdropRow';
import { ConversationAvatar } from '../ConversationAvatar';
import { convTitle, STAR_CHAT_ID } from '../format';
import { GalleryTab } from '../media/GalleryTab';
import { GroupAvatarEdit } from '../media/GroupAvatarEdit';
import { LogTab, SlowModePicker, StaffTab } from '../public/PublicTabs';
import { formatTtlLabel, tPlural } from '../threadFormat';
import { MembersTab } from './MembersTab';
import { TracksTab } from './TracksTab';

export const InfoSheet = memo(function InfoSheet({
  convId,
  onJump,
}: {
  convId: string;
  onJump: (seq: number) => void;
}) {
  const t = useT();
  const lang = useLang();
  const info = useSlice('ui.chat_thread_modals', (m) =>
    m?.info?.conv_id === convId ? m.info : null,
  );
  const conv = useSlice(`chat_conv:${convId}`, (c) => c);
  const thread = useSlice(`chat_thread:${convId}`, (th) => th);
  const members = useSlice(`chat_members:${convId}`, (m) => m);
  const publicState = useSlice('chat.public', (p) => (conv?.kind === 'public' ? p : undefined));
  const [copiedToken, setCopiedToken] = useState<string | null>(null);

  if (!info || !conv) return null;

  const title = convTitle(conv, t);
  const isStar = convId === STAR_CHAT_ID;
  const isGroup = conv.kind === 'group';
  const isPublic = conv.kind === 'public';
  const isOwner = publicState?.role === 'owner';
  const isPublicStaff = Boolean(thread?.is_public_staff);
  const subtitle = isPublic
    ? t('chPubOnline', { count: publicState?.online || conv.members })
    : isGroup
      ? tPlural(t, lang, conv.members, 'chThMembersOne', 'chThMembersFew', 'chThMembersOther')
      : conv.kind === 'self'
        ? t('chThSaved')
        : t('chThreadDirect');

  const tabs: { id: ChatInfoTab; label: string }[] = [
    { id: 'tracks', label: t('chThInfoTracks') },
    { id: 'gallery', label: t('chMedGalleryTab') },
  ];
  if (isGroup) tabs.push({ id: 'members', label: t('chThInfoMembersTab') });
  if (isPublic) tabs.push({ id: 'staff', label: t('chPubStaffTitle') });
  if (isPublic && isPublicStaff) tabs.push({ id: 'log', label: t('chPubLogTitle') });

  const setTab = (tab: ChatInfoTab) => {
    void rpc('ui.chat_info_set_tab', { tab }).catch(() => {});
  };

  const activeInvite = members?.invites[0] ?? null;
  const copyInvite = async (invite: Invite) => {
    let ok = false;
    try {
      await navigator.clipboard.writeText(invite.url);
      ok = true;
      setCopiedToken(invite.token);
      window.setTimeout(() => setCopiedToken(null), 1800);
    } catch {
      ok = false;
    }
    void rpc('ui.chat_invite_copy_done', { ok }).catch(() => {});
  };

  return (
    <aside data-ui="chat-info" className="ch-info">
      <div className="ch-info__head">
        <span className="ch-info__head-title">{t('chThMenuInfo')}</span>
        <button
          type="button"
          title={t('chThInfoClose')}
          aria-label={t('chThInfoClose')}
          onClick={() => void rpc('ui.chat_info_close').catch(() => {})}
          className="ch-icon-round"
        >
          <CloseIcon size={15} />
        </button>
      </div>
      <div className="ch-info__scroll">
        <div className="ch-info__hero">
          {isGroup && !isStar ? (
            <GroupAvatarEdit
              convId={convId}
              title={title}
              src={conv.avatar}
              canEdit={conv.role === 'owner' || conv.role === 'admin'}
            />
          ) : (
            <ConversationAvatar
              id={convId}
              kind={conv.kind}
              src={conv.avatar}
              name={title}
              size={64}
            />
          )}
          <h3 className="ch-info__name">
            {conv.kind === 'direct' && conv.peer ? (
              <StyledNick userId={conv.peer} name={title} compact />
            ) : (
              title
            )}
          </h3>
          {conv.kind === 'direct' && conv.peer && <UserTagBadge userId={conv.peer} compact />}
          <p className="ch-info__sub">{subtitle}</p>
        </div>

        <div className="ch-info__controls">
          {conv.kind !== 'self' && (
            <div className="ch-info__row">
              <div className="ch-info__row-main">
                <BellOffIcon size={15} />
                <span>{t('chThInfoNotifications')}</span>
              </div>
              <Switch
                checked={!conv.muted}
                onChange={() =>
                  void rpc('ui.chat_thread_toggle_mute', { conv: convId }).catch(() => {})
                }
                aria-label={t('chThInfoNotifications')}
              />
            </div>
          )}
          <BackdropRow convId={convId} />
          {thread?.has_timer && (
            <div className="ch-info__sec">
              <div className="ch-info__sec-head">
                <TimerIcon size={14} />
                <span>{t('chThTimerTitle')}</span>
              </div>
              <div className="ch-info__chips">
                {info.ttl_options.map((ttl) => (
                  <button
                    key={String(ttl)}
                    type="button"
                    disabled={!thread.can_set_timer}
                    onClick={() =>
                      void rpc('ui.chat_thread_set_ttl', { conv: convId, ttl }).catch(() => {})
                    }
                    className={
                      (thread.ttl ?? null) === ttl ? 'ch-info__chip is-active' : 'ch-info__chip'
                    }
                  >
                    {formatTtlLabel(ttl, t)}
                  </button>
                ))}
              </div>
            </div>
          )}
          {isPublic && isPublicStaff && (
            <SlowModePicker
              seconds={publicState?.slow_mode_s ?? conv.slow_mode_s}
              options={info.slow_mode_options}
            />
          )}
          {isGroup && members?.can_invite && (
            <div className="ch-info__sec">
              <div className="ch-info__sec-head">
                <LinkIcon size={14} />
                <span>{t('chThInfoInviteLink')}</span>
              </div>
              {activeInvite ? (
                <div className="ch-info__invite">
                  <button
                    type="button"
                    onClick={() => void copyInvite(activeInvite)}
                    className="ch-btn ch-btn--ghost ch-info__invite-copy"
                  >
                    <CopyIcon size={13} />
                    <span>
                      {copiedToken === activeInvite.token ? t('chCopied') : t('chThInfoInviteCopy')}
                    </span>
                  </button>
                  <button
                    type="button"
                    title={t('chThInfoInviteRevoke')}
                    aria-label={t('chThInfoInviteRevoke')}
                    onClick={() =>
                      void rpc('ui.chat_invite_revoke', {
                        conv: convId,
                        token: activeInvite.token,
                      }).catch(() => {})
                    }
                    className="ch-icon-round ch-icon-round--danger"
                  >
                    <TrashIcon size={13} />
                  </button>
                </div>
              ) : (
                <button
                  type="button"
                  disabled={info.invite_busy}
                  onClick={() =>
                    void rpc('ui.chat_invite_create', { conv: convId }).catch(() => {})
                  }
                  className="ch-btn ch-btn--ghost"
                >
                  <LinkIcon size={13} />
                  <span>{t('chThInfoInviteLink')}</span>
                </button>
              )}
            </div>
          )}
        </div>

        <div role="tablist" className="ch-info__tabs">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={info.tab === tab.id}
              onClick={() => setTab(tab.id)}
              className={info.tab === tab.id ? 'ch-info__tab is-active' : 'ch-info__tab'}
            >
              {tab.label}
            </button>
          ))}
        </div>

        {info.tab === 'tracks' && <TracksTab convId={convId} onJump={onJump} />}
        {info.tab === 'gallery' && <GalleryTab convId={convId} />}
        {info.tab === 'members' && <MembersTab convId={convId} myRole={conv.role} />}
        {info.tab === 'staff' && <StaffTab convId={convId} isOwner={isOwner} />}
        {info.tab === 'log' && <LogTab />}
      </div>
    </aside>
  );
});
