import { memo, type ReactNode } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { useLang, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { UserTagBadge } from '../../tags/UserTagBadge';
import { ArrowLeftIcon, TimerIcon, UserIcon } from '../../ui';
import { ConversationAvatar, PublicMark, StaffMark } from '../ConversationAvatar';
import { convTitle, openUserProfile } from '../format';
import { SlowModeChip } from '../public/PublicTabs';
import { formatTtlShort, tPlural } from '../threadFormat';
import { InfoIcon } from '../threadIcons';
import { ThreadMenu } from './ThreadMenu';
import { TypingBars } from './TypingBars';

const ThreadHeaderInner = memo(function ThreadHeaderInner({
  convId,
  isRoom,
  ttl,
  hasTimer,
  isPublicStaff,
  onBack,
  extraActions,
}: {
  convId: string | null;
  isRoom: boolean;
  ttl: number | null;
  hasTimer: boolean;
  isPublicStaff: boolean;
  onBack?: () => void;
  extraActions?: ReactNode;
}) {
  const t = useT();
  const lang = useLang();
  const convKey: `chat_conv:${string}` = convId ? `chat_conv:${convId}` : 'chat_conv:';
  const hasConv = useSlice(convKey, (c) => Boolean(convId && c));
  const convKind = useSlice(convKey, (c) => (convId ? (c?.kind ?? null) : null));
  const convName = useSlice(convKey, (c) => (convId ? (c?.title ?? null) : null));
  const convAvatar = useSlice(convKey, (c) => (convId ? (c?.avatar ?? null) : null));
  const convMembers = useSlice(convKey, (c) => (convId ? (c?.members ?? 0) : 0));
  const convRole = useSlice(convKey, (c) => (convId ? (c?.role ?? 'member') : 'member'));
  const convSlowModeS = useSlice(convKey, (c) => (convId ? (c?.slow_mode_s ?? 0) : 0));
  const convPeer = useSlice(convKey, (c) => (convId ? (c?.peer ?? null) : null));
  const roomTitle = useSlice('ui.chat_shell', (s) => (isRoom ? (s?.room_title ?? null) : null));
  const publicOnline = useSlice('chat.public', (p) =>
    convKind === 'public' ? (p?.online ?? 0) : 0,
  );
  const publicSlow = useSlice('chat.public', (p) =>
    convKind === 'public' ? (p?.slow_mode_s ?? 0) : 0,
  );
  const hasTyping = useSlice(convId ? `chat_typing:${convId}` : 'chat_typing:', (ty) =>
    Boolean(convId && ty && (ty.names.length > 0 || ty.more > 0)),
  );
  const infoOpen = useSlice('ui.chat_thread_modals', (m) =>
    Boolean(convId && m?.info?.conv_id === convId),
  );

  const kind = isRoom ? 'room' : (convKind ?? 'direct');
  const title = isRoom
    ? roomTitle?.trim() || t('chRoom')
    : convTitle(
        hasConv && convKind
          ? { id: convId ?? undefined, kind: convKind, title: convName }
          : convId
            ? { id: convId, kind: 'group', title: null }
            : undefined,
        t,
      );
  const groupLike = kind === 'group' || kind === 'public' || kind === 'room';
  const ttlShort = formatTtlShort(ttl, t);

  const subtitle = isRoom
    ? t('chThreadRoom')
    : kind === 'public'
      ? t('chPubOnline', { count: publicOnline || convMembers })
      : kind === 'group'
        ? tPlural(t, lang, convMembers, 'chThMembersOne', 'chThMembersFew', 'chThMembersOther')
        : kind === 'self'
          ? t('chThSaved')
          : t('chThreadDirect');

  const toggleInfo = () => {
    if (!convId) return;
    if (infoOpen) {
      void rpc('ui.chat_info_close').catch(() => {});
    } else {
      void rpc('ui.chat_info_open', { conv: convId, tab: null }).catch(() => {});
    }
  };

  return (
    <header data-ui="chat-thread-header" className="ch-thread__head">
      {onBack && (
        <button
          type="button"
          className="ch-icon-round"
          aria-label={t('chThreadBack')}
          data-ui="back"
          onClick={onBack}
        >
          <ArrowLeftIcon size={16} />
        </button>
      )}
      <button type="button" disabled={!convId} onClick={toggleInfo} className="ch-thread__head-hit">
        {kind === 'public' ? (
          <PublicMark size={36} live />
        ) : (
          <ConversationAvatar
            id={convId ?? undefined}
            kind={kind}
            src={convAvatar}
            name={title}
            size={36}
          />
        )}
        <div className="ch-thread__head-info">
          <div className="ch-thread__head-row">
            <h2 className="ch-thread__name">
              {kind === 'direct' && convPeer ? (
                <StyledNick userId={convPeer} name={title} compact />
              ) : (
                title
              )}
            </h2>
            {kind === 'direct' && convPeer && <UserTagBadge userId={convPeer} compact />}
            {kind === 'public' && hasConv && <StaffMark role={convRole} size={13} />}
            {ttlShort && (
              <span className="ch-thread__ttl" title={t('chThTimerTitle')}>
                <TimerIcon size={10} />
                <span>{ttlShort}</span>
              </span>
            )}
            {kind === 'public' && <SlowModeChip seconds={publicSlow || convSlowModeS} />}
          </div>
          <div className="ch-thread__sub">
            {hasTyping && convId ? (
              <TypingBars convId={convId} groupLike={groupLike} />
            ) : (
              <span>{subtitle}</span>
            )}
          </div>
        </div>
      </button>
      <div className="ch-thread__acts">
        {convKind === 'direct' && convPeer && (
          <button
            type="button"
            title={t('chProfile')}
            aria-label={t('chProfile')}
            onClick={() => openUserProfile(convPeer)}
            className="ch-icon-round"
          >
            <UserIcon size={15} />
          </button>
        )}
        {convId && (
          <button
            type="button"
            title={t('chThMenuInfo')}
            aria-label={t('chThMenuInfo')}
            aria-pressed={infoOpen}
            onClick={toggleInfo}
            className={infoOpen ? 'ch-icon-round is-active' : 'ch-icon-round'}
          >
            <InfoIcon size={16} />
          </button>
        )}
        {convId && hasConv && !isRoom && (
          <ThreadMenu convId={convId} hasTimer={hasTimer} isPublicStaff={isPublicStaff} />
        )}
        {extraActions}
      </div>
    </header>
  );
});

export const ThreadHeader = memo(function ThreadHeader(props: {
  convId: string | null;
  isRoom: boolean;
  ttl: number | null;
  hasTimer: boolean;
  isPublicStaff: boolean;
  onBack?: () => void;
  extraActions?: ReactNode;
}) {
  return (
    <ProfileScope id="chat-header">
      <ThreadHeaderInner {...props} />
    </ProfileScope>
  );
});
