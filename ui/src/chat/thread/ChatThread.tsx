import { memo, type ReactNode, useCallback, useEffect, useRef } from 'react';
import { rpc, useSlice } from '../../core';
import { ProfileScope } from '../../core/profile';
import { BackdropLayer } from '../backdrop/BackdropLayer';
import { UploadChip } from '../backdrop/UploadChip';
import { Composer } from '../composer/Composer';
import { STAR_CHAT_ID } from '../format';
import { InfoSheet } from '../info/InfoSheet';
import { ThreadDrop } from '../media/ThreadDrop';
import { UploadTray } from '../media/UploadTray';
import { PublicGate, PublicSanctionBar } from '../public/PublicGate';
import { RequestBar } from '../RequestsList';
import { PinnedBar } from './PinnedBar';
import { ThreadHeader } from './ThreadHeader';
import { StarChatGate, ThreadFailed, ThreadGone, ThreadSkeleton } from './ThreadStates';
import { Timeline, type TimelineHandle } from './Timeline';

const ThreadRequestSlot = memo(function ThreadRequestSlot({ convId }: { convId: string }) {
  const conv = useSlice(`chat_conv:${convId}`, (c) => c);
  if (!conv?.request) return null;
  return <RequestBar conv={conv} />;
});

export const ChatThread = memo(function ChatThread({
  conversationId,
  variant,
  onBack,
  isRoom = false,
  bare = false,
  hideComposer = false,
  headerActions,
}: {
  conversationId: string | null;
  variant: 'page' | 'dock';
  onBack?: () => void;
  isRoom?: boolean;
  bare?: boolean;
  hideComposer?: boolean;
  headerActions?: ReactNode;
}) {
  const convKey: `chat_conv:${string}` = conversationId
    ? `chat_conv:${conversationId}`
    : 'chat_conv:';
  const threadKey: `chat_thread:${string}` = conversationId
    ? `chat_thread:${conversationId}`
    : 'chat_thread:';
  const convKind = useSlice(convKey, (c) => (conversationId ? (c?.kind ?? null) : null));
  const convRequest = useSlice(convKey, (c) => Boolean(conversationId && c?.request));
  const authPremium = useSlice('auth.session', (a) => Boolean(a?.premium));
  const subPremium = useSlice('pay.subscription', (s) => Boolean(s?.premium));
  const hasStar = authPremium || subPremium;
  const isStar = !isRoom && conversationId === STAR_CHAT_ID;
  const starLocked = isStar && !hasStar;
  const publicId = useSlice('ui.chat_list', (l) => l?.public_id ?? null);
  const isPublic =
    !isRoom && (convKind === 'public' || (conversationId !== null && conversationId === publicId));
  const publicGate = useSlice('chat.public', (p) => (isPublic ? (p?.gate ?? null) : null));
  const publicMutedUntil = useSlice('chat.public', (p) =>
    isPublic ? (p?.muted_until ?? null) : null,
  );
  const publicMuteReason = useSlice('chat.public', (p) =>
    isPublic ? (p?.mute_reason ?? null) : null,
  );
  const load = useSlice(threadKey, (t) => (conversationId ? (t?.load ?? 'loading') : 'loading'));
  const banner = useSlice(threadKey, (t) => (conversationId ? (t?.banner ?? null) : null));
  const ttl = useSlice(threadKey, (t) => (conversationId ? (t?.ttl ?? null) : null));
  const hasTimer = useSlice(threadKey, (t) => Boolean(conversationId && t?.has_timer));
  const isPublicStaff = useSlice(threadKey, (t) => Boolean(conversationId && t?.is_public_staff));
  const hasPins = useSlice(threadKey, (t) => Boolean(conversationId && t && t.pins.length > 0));
  const infoOpen = useSlice('ui.chat_thread_modals', (m) =>
    Boolean(conversationId && m?.info?.conv_id === conversationId),
  );

  const timelineRef = useRef<TimelineHandle | null>(null);

  useEffect(() => {
    if (!conversationId || starLocked) return;
    void rpc('chat.show', {
      nav: { dock: variant === 'dock', view: 'thread', conv: conversationId },
    }).catch(() => {});
    if (isPublic) {
      void rpc('chat.public_open')
        .then((id) => {
          if (id) void rpc('chat.public_people', { conv: id }).catch(() => {});
        })
        .catch(() => {});
    } else {
      void rpc('chat.open', { conv: conversationId }).catch(() => {});
    }
    return () => {
      void rpc('chat.close', { conv: conversationId }).catch(() => {});
      void rpc('chat.show', {
        nav: { dock: variant === 'dock', view: 'list', conv: null },
      }).catch(() => {});
    };
  }, [conversationId, variant, isPublic, starLocked]);

  const onJump = useCallback((seq: number) => {
    timelineRef.current?.jumpToSeq(seq);
  }, []);

  const retryLoad = useCallback(() => {
    if (!conversationId) return;
    if (isPublic) {
      void rpc('chat.public_open')
        .then((id) => {
          if (id) void rpc('chat.public_people', { conv: id }).catch(() => {});
        })
        .catch(() => {});
    } else {
      void rpc('chat.open', { conv: conversationId }).catch(() => {});
    }
  }, [conversationId, isPublic]);

  const kind = isRoom ? 'room' : isPublic ? 'public' : (convKind ?? 'direct');
  const showPublicSanction =
    isPublic && (banner === 'banned' || Boolean(publicMutedUntil && publicMutedUntil > 0));

  let body: ReactNode;
  if (starLocked) {
    body = <StarChatGate />;
  } else if (publicGate) {
    body = <PublicGate gate={publicGate} />;
  } else if (!conversationId || load === 'loading') {
    body = <ThreadSkeleton />;
  } else if (load === 'failed') {
    body = <ThreadFailed onRetry={retryLoad} />;
  } else if (load === 'gone') {
    body = isStar ? <StarChatGate /> : <ThreadGone />;
  } else {
    body = <Timeline key={conversationId} ref={timelineRef} convId={conversationId} kind={kind} />;
  }

  return (
    <ProfileScope id="chat-thread">
      <div
        data-ui={isRoom && !bare ? 'chat-room' : 'chat-thread'}
        data-kind={kind}
        className={infoOpen ? 'ch-thread has-info' : 'ch-thread'}
      >
        {conversationId && !bare && <BackdropLayer convId={conversationId} />}
        {conversationId && !bare && (
          <div className="ch-bg-chip-thread">
            <UploadChip convId={conversationId} scope={conversationId} />
          </div>
        )}
        {conversationId && <ThreadDrop convId={conversationId} />}
        <div className="ch-thread__col">
          {!bare && (
            <ThreadHeader
              convId={conversationId}
              isRoom={isRoom}
              ttl={ttl}
              hasTimer={hasTimer}
              isPublicStaff={isPublicStaff}
              onBack={onBack}
              extraActions={headerActions}
            />
          )}
          {conversationId && convRequest && <ThreadRequestSlot convId={conversationId} />}
          {conversationId && hasPins && !publicGate && !starLocked && (
            <PinnedBar convId={conversationId} onJump={onJump} />
          )}
          <div className="ch-thread__main">{body}</div>
          {conversationId && !starLocked && (
            <UploadTray currentConvId={conversationId} place="thread" />
          )}
          {conversationId &&
            !hideComposer &&
            !publicGate &&
            !starLocked &&
            load === 'ready' &&
            (showPublicSanction ? (
              <PublicSanctionBar
                banned={banner === 'banned'}
                mutedUntil={publicMutedUntil}
                reason={publicMuteReason}
              />
            ) : (
              <Composer convId={conversationId} isPublic={isPublic} />
            ))}
        </div>
        {conversationId && !bare && infoOpen && (
          <InfoSheet convId={conversationId} onJump={onJump} />
        )}
      </div>
    </ProfileScope>
  );
});
