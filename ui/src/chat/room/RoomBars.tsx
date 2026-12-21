import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatRoomMutedView, RoomChatLink, RoomExit } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import {
  ClockIcon,
  CrownIcon,
  HourglassIcon,
  LoaderIcon,
  MessageCircleIcon,
  MicOffIcon,
  RotateCcwIcon,
} from '../../ui';
import { formatClockSeconds } from '../backdrop/format';
import { UserMinusIcon } from '../threadIcons';

const RING = 30;
const STROKE = 2.5;
const RADIUS = (RING - STROKE) / 2;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

export const HandoffBanner = memo(function HandoffBanner() {
  const t = useT();
  const handoff = useSlice('ui.chat_room_shell', (s) => s?.handoff ?? null);
  if (!handoff) return null;

  return (
    <div className="ch-rm-handoff-wrap">
      <div role="status" className="ch-rm-handoff">
        <span className="ch-rm-handoff__ico">
          <CrownIcon size={12} />
        </span>
        <span className="ch-rm-handoff__txt">
          {handoff.mine ? t('chRmHandoffMine') : t('chRmHandoffOther', { name: handoff.name })}
        </span>
      </div>
    </div>
  );
});

export const MutedBar = memo(function MutedBar({ muted }: { muted: ChatRoomMutedView }) {
  const t = useT();
  const share = Math.max(0, Math.min(1, muted.share_milli / 1000));

  return (
    <div className="ch-rm-muted">
      <span className="ch-rm-muted__ring-wrap">
        <svg width={RING} height={RING} className="ch-rm-muted__svg" aria-hidden="true">
          <circle
            cx={RING / 2}
            cy={RING / 2}
            r={RADIUS}
            fill="none"
            className="ch-rm-muted__track"
            strokeWidth={STROKE}
          />
          <circle
            cx={RING / 2}
            cy={RING / 2}
            r={RADIUS}
            fill="none"
            className="ch-rm-muted__fill"
            strokeWidth={STROKE}
            strokeLinecap="round"
            strokeDasharray={CIRCUMFERENCE}
            strokeDashoffset={CIRCUMFERENCE * (1 - share)}
          />
        </svg>
        <MicOffIcon size={13} />
      </span>
      <span className="ch-rm-muted__title">{t('chRmMutedTitle')}</span>
      <span className="ch-rm-muted__time">{formatClockSeconds(muted.left_s)}</span>
    </div>
  );
});

export const RoomQuiet = memo(function RoomQuiet({
  link,
  purged,
}: {
  link: RoomChatLink;
  purged: boolean;
}) {
  const t = useT();
  if (link === 'idle' || link === 'opening') {
    return (
      <div className="ch-rm-quiet">
        <LoaderIcon size={20} className="ch-bg-spin" />
      </div>
    );
  }
  const failed = link === 'failed';
  const textKey = purged ? 'chRmQuietGone' : failed ? 'chRmQuietFailed' : 'chRmQuietOff';

  return (
    <div className="ch-rm-quiet">
      <span className="ch-rm-quiet__ico">
        <MessageCircleIcon size={20} />
      </span>
      <p className="ch-rm-quiet__txt">{t(textKey)}</p>
      {failed && (
        <button
          type="button"
          onClick={() => void rpc('rooms.chat_retry').catch(() => {})}
          className="ch-rm-quiet__btn"
        >
          <RotateCcwIcon size={13} />
          <span>{t('chRmQuietRetry')}</span>
        </button>
      )}
    </div>
  );
});

export const RoomExitCard = memo(function RoomExitCard({
  exit,
  code,
}: {
  exit: RoomExit;
  code: string | null;
}) {
  const t = useT();
  const titleKey =
    exit === 'ended' ? 'chRmExitEnded' : exit === 'kicked' ? 'chRmExitKicked' : 'chRmExitEvicted';

  return (
    <div className="ch-rm-exit">
      <span className={`ch-rm-exit__ring is-${exit}`}>
        {exit === 'ended' ? (
          <HourglassIcon size={26} />
        ) : exit === 'kicked' ? (
          <UserMinusIcon size={26} />
        ) : (
          <ClockIcon size={26} />
        )}
      </span>
      <div className="ch-rm-exit__meta">
        <p className="ch-rm-exit__title">{t(titleKey)}</p>
        {code && <p className="ch-rm-exit__code">{code}</p>}
      </div>
      <button
        type="button"
        onClick={() => void rpc('rooms.chat_dismiss').catch(() => {})}
        className="ch-rm-exit__btn"
      >
        {t('chRmExitClose')}
      </button>
    </div>
  );
});
