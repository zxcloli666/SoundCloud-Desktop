import { memo } from 'react';
import { backdropPresetOf } from '../assets/backdrops';
import type { TogetherOpenRoomItem } from '../core/gen/rpc';
import { useT } from '../i18n';
import { StyledNick } from '../nick/StyledNick';
import { Avatar, imageProxyUrl, LoaderIcon, SafeImg, StarIcon, UsersIcon } from '../ui';

export const OpenRoomRow = memo(function OpenRoomRow({
  room,
  joining,
  disabled,
  onJoin,
}: {
  room: TogetherOpenRoomItem;
  joining: boolean;
  disabled: boolean;
  onJoin: (hostId: string) => void;
}) {
  const t = useT();
  const preset = backdropPresetOf(room.backdrop_preset);
  const cover = imageProxyUrl(room.cover_raw, 't200x200');
  const accent = room.cover_accent;
  const trackText = room.track_line ?? t('tgNothingYet');

  return (
    <div
      data-ui="open-room"
      data-accent={accent !== null ? String(accent) : undefined}
      className="tg-open-row"
    >
      <div className="tg-open-row__bg" aria-hidden="true">
        {preset && (
          <>
            <SafeImg
              src={preset.tile}
              alt=""
              draggable={false}
              decoding="async"
              loading="lazy"
              className="tg-open-row__tile"
            />
            <span className="tg-open-row__scrim" data-tone={preset.tone} />
          </>
        )}
        {accent !== null && !preset && <span className="tg-open-row__tint" />}
      </div>

      <div className="tg-open-row__inner">
        <div className="tg-open-row__art-wrap">
          <div className="tg-open-row__art">
            <SafeImg src={cover} alt="" decoding="async" loading="lazy" />
          </div>
          <Avatar
            src={room.host_avatar_url}
            alt={room.host_name}
            size={18}
            className="tg-open-row__avatar"
          />
        </div>

        <div className="tg-open-row__meta">
          <p className="tg-open-row__host">
            <span className="tg-open-row__name">
              {room.title ?? <StyledNick userId={room.host_id} name={room.host_name} compact />}
            </span>
            {room.star_host && (
              <span className="tg-star-mark" title={t('tgStarHost')} aria-label={t('tgStarHost')}>
                <StarIcon size={8} filled />
              </span>
            )}
          </p>
          <p className={preset ? 'tg-open-row__track is-over-art' : 'tg-open-row__track'}>
            {trackText}
          </p>
        </div>

        <span
          className={room.full ? 'tg-seats is-full' : 'tg-seats'}
          title={t('tgSeatsOf', { value: room.listeners, max: room.capacity })}
        >
          <span className="tg-seats__num">
            <UsersIcon size={11} />
            {room.listeners}/{room.capacity}
          </span>
          <span className="tg-seats__bar" aria-hidden="true">
            <span
              className="tg-seats__fill"
              style={{ transform: `scaleX(${Math.min(1, room.seat_ratio / 1000)})` }}
            />
          </span>
        </span>

        <button
          type="button"
          disabled={room.full || disabled}
          onClick={() => onJoin(room.host_id)}
          className="tg-open-row__join"
        >
          {joining ? (
            <LoaderIcon size={13} className="tg-spin" />
          ) : (
            t(room.full ? 'tgOpenFull' : 'tgJoin')
          )}
        </button>
      </div>
    </div>
  );
});
