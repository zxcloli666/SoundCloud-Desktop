import { memo } from 'react';
import { useSlice } from '../../core';
import type { SystemEvent } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { unreadLabel } from '../format';
import { HistoryLockedBanner } from '../HistoryLockedBanner';
import { ModeratorRow, SuggestCard, TrackChangeRow } from '../room/RoomSystemRow';
import { formatDayHeading, formatSystemRow, tPlural } from '../threadFormat';
import { ChevronDownIcon } from '../threadIcons';

export const DaySeparator = memo(function DaySeparator({ dayKey }: { dayKey: string }) {
  const t = useT();
  const lang = useLang();
  const clock = useSlice('ui.chat_thread_clock', (c) => c);
  return (
    <div data-ui="chat-day-sep" className="ch-sep-day">
      <span className="ch-sep-day__pill">{formatDayHeading(dayKey, clock, t, lang)}</span>
    </div>
  );
});

export const UnreadDivider = memo(function UnreadDivider({ count }: { count: number }) {
  const t = useT();
  const lang = useLang();
  return (
    <div data-ui="chat-unread-sep" className="ch-sep-unread">
      <span className="ch-sep-unread__line" />
      <span className="ch-sep-unread__label">
        {tPlural(t, lang, count, 'chThUnreadOne', 'chThUnreadFew', 'chThUnreadOther')}
      </span>
      <span className="ch-sep-unread__line" />
    </div>
  );
});

export const SystemRow = memo(function SystemRow({ row }: { row: SystemEvent }) {
  const t = useT();
  const lang = useLang();
  const userId = row.target ?? row.actor ?? null;
  const user = useSlice(userId ? `chat_user:${userId}` : 'chat_user:', (u) =>
    userId ? u : undefined,
  );
  if (row.kind === 'track' && row.track) {
    return <TrackChangeRow track={row.track} />;
  }
  if (row.kind === 'suggest' && row.track) {
    return <SuggestCard event={row} track={row.track} by={row.name ?? user?.name ?? ''} />;
  }
  if (row.kind === 'moderator') {
    return <ModeratorRow name={row.name ?? user?.name ?? ''} on={row.on !== false} />;
  }
  return (
    <div data-ui="chat-system-row" className="ch-sep-sys">
      <span className="ch-sep-sys__pill">{formatSystemRow(row, t, lang, user?.name)}</span>
    </div>
  );
});

export const HistorySlot = memo(function HistorySlot({ locked }: { locked: boolean }) {
  if (!locked) return null;
  return (
    <div className="ch-tl__history">
      <HistoryLockedBanner />
    </div>
  );
});

export const FloatingDay = memo(function FloatingDay({
  dayKey,
  visible,
}: {
  dayKey: string | null;
  visible: boolean;
}) {
  const t = useT();
  const lang = useLang();
  const clock = useSlice('ui.chat_thread_clock', (c) => c);
  if (!dayKey) return null;
  return (
    <div aria-hidden="true" className={visible ? 'ch-tl__float-day is-shown' : 'ch-tl__float-day'}>
      <span className="ch-sep-day__pill">{formatDayHeading(dayKey, clock, t, lang)}</span>
    </div>
  );
});

export const JumpButton = memo(function JumpButton({
  visible,
  unread,
  onClick,
}: {
  visible: boolean;
  unread: number;
  onClick: () => void;
}) {
  const t = useT();
  if (!visible) return null;
  return (
    <button
      type="button"
      data-ui="chat-jump-bottom"
      aria-label={t('chThToBottom')}
      title={t('chThToBottom')}
      onClick={onClick}
      className="ch-tl__jump"
    >
      {unread > 0 && <span className="ch-tl__jump-badge">{unreadLabel(unread)}</span>}
      <ChevronDownIcon size={18} />
    </button>
  );
});
