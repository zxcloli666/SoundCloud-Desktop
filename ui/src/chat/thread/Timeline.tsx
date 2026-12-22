import {
  forwardRef,
  memo,
  useCallback,
  useEffect,
  useImperativeHandle,
  useMemo,
  useRef,
  useState,
} from 'react';
import { isPageVisible, rpc, usePageVisible, useSlice } from '../../core';
import type { ChatMsg, ConversationKind } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import * as store from '../../core/store';
import { LoaderIcon } from '../../ui';
import { MessageRow } from '../bubbles/MessageRow';
import { DaySeparator, FloatingDay, HistorySlot, JumpButton, UnreadDivider } from './Separators';
import { ThreadEmpty } from './ThreadStates';
import { VirtualTimeline, type VirtualTimelineHandle, type VisibleRange } from './VirtualTimeline';

export interface TimelineHandle {
  jumpToSeq: (seq: number) => void;
  scrollToBottom: (smooth?: boolean) => void;
}

function findClientIdBySeq(convId: string, rows: readonly string[], seq: number): string | null {
  for (let i = rows.length - 1; i >= 0; i -= 1) {
    const row = rows[i];
    if (!row?.startsWith('msg:')) continue;
    const cid = row.slice(4);
    const msg = store.get(`chat_msg:${convId}:${cid}`) as ChatMsg | undefined;
    if (msg?.seq === seq) return cid;
  }
  return null;
}

function findTopDayKey(rows: readonly string[], firstVisible: number): string | null {
  for (let i = Math.min(firstVisible, rows.length - 1); i >= 0; i -= 1) {
    const r = rows[i];
    if (r?.startsWith('day:')) return r.slice(4);
  }
  return null;
}

function maxPostedSeq(
  convId: string,
  rows: readonly string[],
  firstIndex: number,
  lastIndex: number,
): number {
  const start = Math.max(0, firstIndex);
  const end = Math.min(rows.length - 1, lastIndex);
  let maxSeq = 0;
  for (let i = end; i >= start; i -= 1) {
    const r = rows[i];
    if (!r?.startsWith('msg:')) continue;
    const msg = store.get(`chat_msg:${convId}:${r.slice(4)}`) as ChatMsg | undefined;
    if (msg?.seq && msg.seq > maxSeq) {
      maxSeq = msg.seq;
    }
  }
  return maxSeq;
}

const TimelineInner = memo(
  forwardRef<
    TimelineHandle,
    {
      convId: string;
      kind: ConversationKind;
    }
  >(function TimelineInner({ convId, kind }, ref) {
    const thread = useSlice(`chat_thread:${convId}`, (t) => t);
    const vlistRef = useRef<VirtualTimelineHandle | null>(null);
    const seenSeqRef = useRef(0);
    const inFlightSeenRef = useRef(0);
    const highlightTimerRef = useRef<number | null>(null);
    const pendingJumpSeqRef = useRef<number | null>(null);

    const [atBottom, setAtBottom] = useState(false);
    const [settled, setSettled] = useState(false);
    const settledRef = useRef(false);
    settledRef.current = settled;
    const [scrolling, setScrolling] = useState(false);
    const [floatDay, setFloatDay] = useState<string | null>(null);
    const [highlightId, setHighlightId] = useState<string | null>(null);
    const pageVisible = usePageVisible();
    const ready = thread?.load === 'ready';
    const tailActive = settled && atBottom && !thread?.more_after && pageVisible;

    useEffect(() => {
      void rpc('chat.tail', { conv: convId, at_bottom: tailActive }).catch(() => {});
    }, [convId, tailActive]);

    useEffect(() => {
      return () => {
        void rpc('chat.tail', { conv: convId, at_bottom: false }).catch(() => {});
      };
    }, [convId]);

    const rows = thread?.rows ?? [];
    const rowsRef = useRef(rows);
    rowsRef.current = rows;

    const flashClientId = useCallback((clientId: string) => {
      setHighlightId(clientId);
      if (highlightTimerRef.current !== null) window.clearTimeout(highlightTimerRef.current);
      highlightTimerRef.current = window.setTimeout(() => setHighlightId(null), 1500);
    }, []);

    useEffect(() => {
      return () => {
        if (highlightTimerRef.current !== null) window.clearTimeout(highlightTimerRef.current);
      };
    }, []);

    useEffect(() => {
      const targetSeq = pendingJumpSeqRef.current;
      if (targetSeq === null) return;
      const cid = findClientIdBySeq(convId, rows, targetSeq);
      if (cid) {
        pendingJumpSeqRef.current = null;
        vlistRef.current?.scrollToKey(`msg:${cid}`);
        flashClientId(cid);
      }
    }, [convId, rows, flashClientId]);

    const jumpToSeq = useCallback(
      (seq: number) => {
        const cid = findClientIdBySeq(convId, rowsRef.current, seq);
        if (cid && vlistRef.current?.scrollToKey(`msg:${cid}`)) {
          flashClientId(cid);
          return;
        }
        pendingJumpSeqRef.current = seq;
        void rpc('chat.jump', { conv: convId, seq }).catch(() => {});
      },
      [convId, flashClientId],
    );

    const scrollToBottom = useCallback(
      (smooth = true) => {
        if (thread?.more_after) {
          void rpc('chat.open', { conv: convId }).catch(() => {});
          return;
        }
        vlistRef.current?.scrollToBottom(smooth);
      },
      [convId, thread?.more_after],
    );

    useImperativeHandle(ref, () => ({ jumpToSeq, scrollToBottom }), [jumpToSeq, scrollToBottom]);

    const sendSeen = useCallback(
      (seq: number) => {
        if (seq <= 0 || seq <= seenSeqRef.current || seq <= inFlightSeenRef.current) return;
        inFlightSeenRef.current = seq;
        void rpc('chat.seen', { conv: convId, seq })
          .then(() => {
            if (seq > seenSeqRef.current) seenSeqRef.current = seq;
          })
          .catch(() => {})
          .finally(() => {
            if (inFlightSeenRef.current === seq) inFlightSeenRef.current = 0;
          });
      },
      [convId],
    );

    useEffect(() => {
      if (!tailActive || rows.length === 0) return;
      sendSeen(maxPostedSeq(convId, rows, 0, rows.length - 1));
    }, [tailActive, convId, rows, sendSeen]);

    const onRangeChange = useCallback(
      (range: VisibleRange) => {
        const curRows = rowsRef.current;
        const day = findTopDayKey(curRows, range.firstVisible);
        setFloatDay((prev) => (prev === day ? prev : day));

        if (!settledRef.current || !isPageVisible()) return;
        sendSeen(maxPostedSeq(convId, curRows, range.firstVisible, range.lastVisible));
      },
      [convId, sendSeen],
    );

    const onNearTop = useCallback(() => {
      if (thread?.more_before && !thread.loading_before) {
        void rpc('chat.load_before', { conv: convId }).catch(() => {});
      }
    }, [convId, thread?.more_before, thread?.loading_before]);

    const onNearBottom = useCallback(() => {
      if (thread?.more_after && !thread.loading_after) {
        void rpc('chat.load_after', { conv: convId }).catch(() => {});
      }
    }, [convId, thread?.more_after, thread?.loading_after]);

    const groupLike = kind === 'group' || kind === 'public' || kind === 'room';
    const isPublic = kind === 'public';
    const unreadCount = thread?.unread_count ?? 0;

    const renderRow = useCallback(
      (key: string) => {
        if (key.startsWith('day:')) {
          return <DaySeparator dayKey={key.slice(4)} />;
        }
        if (key === 'unread') {
          return <UnreadDivider count={Math.max(1, unreadCount)} />;
        }
        if (key.startsWith('msg:')) {
          const cid = key.slice(4);
          return (
            <MessageRow
              convId={convId}
              clientId={cid}
              groupLike={groupLike}
              isPublic={isPublic}
              highlighted={highlightId === cid}
              onJump={jumpToSeq}
            />
          );
        }
        return null;
      },
      [convId, groupLike, isPublic, highlightId, jumpToSeq, unreadCount],
    );

    const historyLocked = thread?.banner === 'history_locked';
    const headerSlot = useMemo(() => <HistorySlot locked={historyLocked} />, [historyLocked]);
    const handleJumpBottom = useCallback(() => scrollToBottom(true), [scrollToBottom]);

    if (rows.length === 0) {
      return (
        <div className="ch-tl">
          {headerSlot}
          <ThreadEmpty kind={kind} />
        </div>
      );
    }

    return (
      <div className="ch-tl">
        <FloatingDay dayKey={floatDay} visible={scrolling} />
        {thread?.loading_before && (
          <div className="ch-tl__spin is-top">
            <LoaderIcon size={15} />
          </div>
        )}
        <VirtualTimeline
          ref={vlistRef}
          rows={rows}
          ready={ready}
          renderRow={renderRow}
          headerSlot={headerSlot}
          onRangeChange={onRangeChange}
          onAtBottomChange={setAtBottom}
          onSettledChange={setSettled}
          onNearTop={onNearTop}
          onNearBottom={onNearBottom}
          onScrollingChange={setScrolling}
        />
        {thread?.loading_after && (
          <div className="ch-tl__spin is-bottom">
            <LoaderIcon size={15} />
          </div>
        )}
        <JumpButton
          visible={settled && (!atBottom || Boolean(thread?.more_after))}
          unread={unreadCount}
          onClick={handleJumpBottom}
        />
      </div>
    );
  }),
);

export const Timeline = memo(
  forwardRef<TimelineHandle, { convId: string; kind: ConversationKind }>(
    function Timeline(props, ref) {
      return (
        <ProfileScope id="chat-timeline">
          <TimelineInner ref={ref} {...props} />
        </ProfileScope>
      );
    },
  ),
);
