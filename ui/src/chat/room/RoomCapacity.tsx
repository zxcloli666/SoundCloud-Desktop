import { memo } from 'react';
import { useCapabilities, useSlice } from '../../core';
import { useLang, useT } from '../../i18n';
import { navigate } from '../../router';
import { Button, PauseIcon, ShieldIcon, StarIcon, UsersIcon, usePerfGates } from '../../ui';
import { tPlural } from '../threadFormat';
import { useRoomPopoverClose } from './RoomPopover';

type SeatKind = 'taken' | 'over' | 'free' | 'star';

function seatOf(index: number, members: number, capacity: number): SeatKind {
  if (index < members) return index < capacity ? 'taken' : 'over';
  return index < capacity ? 'free' : 'star';
}

export const SeatStrip = memo(function SeatStrip({
  members,
  capacity,
  preview,
}: {
  members: number;
  capacity: number;
  preview: number | null;
}) {
  const perf = usePerfGates();
  const total = Math.max(preview ?? capacity, members, capacity);
  const seats = Array.from({ length: total }, (_, idx) => seatOf(idx, members, capacity));

  return (
    <div aria-hidden="true" className="ch-rm-seats">
      {seats.map((seat, idx) => {
        const extra = idx >= capacity;
        const delay = (idx - capacity) * 28;
        const cls = [
          'ch-rm-seat',
          `is-${seat}`,
          extra && 'is-extra',
          seat === 'star' && !perf.light && 'is-wave',
          seat === 'taken' && perf.glow && 'is-glow',
        ]
          .filter(Boolean)
          .join(' ');
        return (
          <span
            key={idx}
            className={cls}
            style={extra ? { animationDelay: `${delay}ms` } : undefined}
          />
        );
      })}
    </div>
  );
});

export const RoomCapacity = memo(function RoomCapacity() {
  const t = useT();
  const caps = useCapabilities();
  const lang = useLang();
  const closePop = useRoomPopoverClose();
  const m = useSlice('ui.chat_room_members', (s) => s);
  if (!m) return null;

  const preview = m.is_host && !m.star_host ? m.star_capacity : null;
  const over = m.seats_state === 'over';
  const showPaused = (m.is_host && m.seats_state !== 'open') || over;
  const modOver = m.moderators_count > m.mods_max;

  return (
    <div data-ui="room-capacity" className="ch-rm-cap">
      <div className="ch-rm-cap__head">
        {m.star_host ? (
          <span className="ch-rm-star-mark">
            <StarIcon size={9} filled />
          </span>
        ) : (
          <span className="ch-rm-muted-ico">
            <UsersIcon size={13} />
          </span>
        )}
        <span className="ch-rm-rule-label">
          {tPlural(
            t,
            lang,
            m.capacity,
            'chRmPerksSeatsOne',
            'chRmPerksSeatsFew',
            'chRmPerksSeatsOther',
          )}
        </span>
        <span className={over ? 'ch-rm-cap__num is-warn' : 'ch-rm-cap__num'}>
          {m.member_count}/{m.capacity}
        </span>
      </div>

      <SeatStrip members={m.member_count} capacity={m.capacity} preview={preview} />

      {preview !== null && caps.payments && (
        <div className="ch-rm-cap__star">
          {m.star_state === 'free' ? (
            <>
              <span className="ch-rm-cap__star-lbl">
                <StarIcon size={10} filled />
                <span>{t('chRmPerksWithStar', { count: preview })}</span>
              </span>
              <Button
                variant="primary"
                size="sm"
                onClick={() => {
                  closePop();
                  navigate('/star');
                }}
              >
                STAR
              </Button>
            </>
          ) : (
            <span className="ch-rm-policy__soon">{t('chRmPerksStarSoon')}</span>
          )}
        </div>
      )}

      {showPaused && (
        <div className="ch-rm-cap__paused">
          <PauseIcon size={11} />
          <span className="ch-rm-cap__paused-lbl">{t('chRmPerksPaused')}</span>
          {over && <span className="ch-rm-cap__paused-sub">{t('chRmPerksNobodyKicked')}</span>}
        </div>
      )}

      {m.is_host && m.moderation && (
        <div className="ch-rm-cap__mods">
          <ShieldIcon size={13} className="ch-rm-muted-ico" />
          <span className="ch-rm-rule-label">{t('chRmPerksModerators')}</span>
          {!m.star_host && (
            <span className="ch-rm-cap__mod-star">
              <StarIcon size={9} filled />
              {m.star_mods_max}
            </span>
          )}
          <span className={modOver ? 'ch-rm-cap__num is-warn' : 'ch-rm-cap__num'}>
            {m.moderators_count}/{m.mods_max}
          </span>
        </div>
      )}
    </div>
  );
});
