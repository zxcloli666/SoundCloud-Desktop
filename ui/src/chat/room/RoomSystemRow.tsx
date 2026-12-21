import { memo, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { Embed, SystemEvent } from '../../core/gen/rpc';
import { ProfileScope } from '../../core/profile';
import { useT } from '../../i18n';
import { CheckIcon, DiscIcon, imageProxyUrl, ListPlusIcon, LoaderIcon, ShieldIcon } from '../../ui';

export const TrackChangeRow = memo(function TrackChangeRow({ track }: { track: Embed }) {
  const cover = imageProxyUrl(track.artwork_url, 't200x200');
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);
  return (
    <ProfileScope id="chat-room-track-row">
      <div className="ch-rm-track-row">
        <span className="ch-rm-track-pill">
          <span className="ch-rm-track-pill__art">
            {cover && brokenSrc !== cover ? (
              <img src={cover} alt="" onError={() => setBrokenSrc(cover)} />
            ) : (
              <DiscIcon size={12} />
            )}
          </span>
          <span className="ch-rm-track-pill__txt">
            <span className="ch-rm-track-pill__title">{track.title}</span>
            {track.artist && <span className="ch-rm-track-pill__artist"> {track.artist}</span>}
          </span>
        </span>
      </div>
    </ProfileScope>
  );
});

export const SuggestCard = memo(function SuggestCard({
  event,
  track,
  by,
}: {
  event: SystemEvent;
  track: Embed;
  by: string;
}) {
  const t = useT();
  const isHost = useSlice('ui.chat_room_suggest', (s) => s?.is_host ?? false);
  const playing = useSlice('ui.chat_room_suggest', (s) => s?.playing_urn === track.urn);
  const queued = useSlice('ui.chat_room_suggest', (s) =>
    Boolean(s?.queued_urns.includes(track.urn)),
  );
  const queuing = useSlice('ui.chat_room_suggest', (s) =>
    Boolean(s?.queuing_urns.includes(track.urn)),
  );
  const added = event.role === 'admin' || event.role === 'owner' || queued;
  const cover = imageProxyUrl(track.artwork_url, 't200x200');
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  return (
    <div className="ch-rm-sug-card-wrap">
      <div className="ch-rm-sug-card">
        <div className="ch-rm-sug-card__top">
          <span className="ch-rm-sug-card__art">
            {cover && brokenSrc !== cover ? (
              <img src={cover} alt="" onError={() => setBrokenSrc(cover)} />
            ) : (
              <DiscIcon size={14} />
            )}
          </span>
          <span className="ch-rm-sug-card__meta">
            <span className="ch-rm-sug-card__title">{track.title}</span>
            {track.artist && <span className="ch-rm-sug-card__artist">{track.artist}</span>}
          </span>
        </div>
        <div className="ch-rm-sug-card__bot">
          <span className="ch-rm-sug-card__by">
            {t(added ? 'chRmSuggestAddedBy' : 'chRmSuggestBy', { name: by })}
          </span>
          {playing ? (
            <span className="ch-rm-sug-card__playing">{t('chRmSuggestPlaying')}</span>
          ) : added ? (
            <span className="ch-rm-sug-card__done">
              <CheckIcon size={12} />
              <span>{t('chRmSuggestQueued')}</span>
            </span>
          ) : isHost ? (
            <button
              type="button"
              disabled={queuing}
              onClick={() =>
                void rpc('ui.chat_room_suggest_queue', { urn: track.urn }).catch(() => {})
              }
              className="ch-rm-sug-card__qbtn"
            >
              {queuing ? (
                <LoaderIcon size={12} className="ch-bg-spin" />
              ) : (
                <ListPlusIcon size={12} />
              )}
              <span>{t('chRmSuggestQueue')}</span>
            </button>
          ) : null}
        </div>
      </div>
    </div>
  );
});

export const ModeratorRow = memo(function ModeratorRow({
  name,
  on,
}: {
  name: string;
  on: boolean;
}) {
  const t = useT();
  return (
    <div className="ch-rm-mod-row">
      <span className="ch-rm-mod-row__pill">
        <ShieldIcon size={12} className="ch-rm-mod-row__ico" />
        <span>{t(on ? 'chRmModeratorRow' : 'chRmModeratorOffRow', { name })}</span>
      </span>
    </div>
  );
});
