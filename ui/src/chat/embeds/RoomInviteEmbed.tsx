import { memo, useCallback, useEffect, useState } from 'react';
import { rpc, usePageVisible, useSlice } from '../../core';
import type { Embed } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { imageProxyUrl, MusicNoteIcon, RadioIcon, StarIcon, UsersIcon } from '../../ui';
import { EmbedShell } from './EmbedShell';

export const RoomInviteEmbed = memo(function RoomInviteEmbed({
  embed,
  compact = false,
  onRemove,
}: {
  embed: Embed;
  compact?: boolean;
  onRemove?: () => void;
}) {
  const t = useT();
  const visible = usePageVisible();
  const code = embed.room?.code ?? '';
  const preview = useSlice(code ? `ui_chat_room_preview:${code}` : 'ui_chat_room_preview:', (v) =>
    code ? v : undefined,
  );

  useEffect(() => {
    if (!code) return;
    void rpc('ui.chat_embed_watch_room', { code, active: true }).catch(() => {});
    return () => {
      void rpc('ui.chat_embed_watch_room', { code, active: false }).catch(() => {});
    };
  }, [code]);

  const join = useCallback(() => {
    if (!code) return;
    void rpc('ui.chat_embed_join_room', { code }).catch(() => {});
  }, [code]);

  const live = preview ? preview.live : true;
  const closed = Boolean(preview && !preview.live);
  const full = Boolean(preview?.full);
  const here = Boolean(preview?.here);
  const joining = Boolean(preview?.joining);
  const title =
    preview?.title?.trim() || embed.room?.title?.trim() || embed.title || t('chEmbRoomUntitled');
  const host = preview?.host?.trim() || embed.room?.host?.trim() || embed.artist || '';
  const cover = imageProxyUrl(
    preview?.cover_url ?? preview?.track_art ?? embed.artwork_url,
    't200x200',
  );
  const trackArt = imageProxyUrl(preview?.track_art ?? null, 't120x120');
  const [brokenCover, setBrokenCover] = useState<string | null>(null);
  const [brokenTrackArt, setBrokenTrackArt] = useState<string | null>(null);

  return (
    <EmbedShell kind="room_invite" compact={compact} closed={closed} onRemove={onRemove}>
      <div className="ch-emb__ticket">
        <div className="ch-emb__ticket-main">
          <div className="ch-emb__ticket-head">
            <span className={live ? 'ch-emb__live-dot is-live' : 'ch-emb__live-dot'}>
              {live && visible && <span aria-hidden="true" className="ch-emb__live-ring" />}
              <RadioIcon size={11} />
              <span>{closed ? t('chEmbRoomClosed') : t('chEmbRoomLive')}</span>
            </span>
            {preview?.live && (
              <span className="ch-emb__cap">
                <UsersIcon size={11} />
                <span>
                  {preview.capacity > 0
                    ? `${preview.listeners}/${preview.capacity}`
                    : preview.listeners}
                </span>
              </span>
            )}
          </div>
          <div className="ch-emb__title ch-emb__title--static">{title}</div>
          {host && (
            <div className="ch-emb__sub ch-emb__host">
              <span className="ch-emb__host-name">{t('chEmbRoomHost', { name: host })}</span>
              {preview?.host_star && (
                <span className="ch-emb__star">
                  <StarIcon size={11} filled />
                </span>
              )}
            </div>
          )}
          {!compact && preview?.live && preview.track_title && (
            <div className="ch-emb__now">
              {trackArt && brokenTrackArt !== trackArt ? (
                <img
                  src={trackArt}
                  alt=""
                  className="ch-emb__now-art"
                  decoding="async"
                  onError={() => setBrokenTrackArt(trackArt)}
                />
              ) : (
                <MusicNoteIcon size={12} />
              )}
              <span className="ch-emb__now-copy">
                {preview.track_title}
                {preview.track_artist ? ` · ${preview.track_artist}` : ''}
              </span>
            </div>
          )}
        </div>
        {!compact && (
          <div className="ch-emb__ticket-stub">
            {cover && brokenCover !== cover && (
              <img
                src={cover}
                alt=""
                className="ch-emb__ticket-art"
                decoding="async"
                onError={() => setBrokenCover(cover)}
              />
            )}
            <button
              type="button"
              disabled={closed || full || here || joining || !code}
              onClick={join}
              className={
                here
                  ? 'ch-emb__join is-here'
                  : closed || full
                    ? 'ch-emb__join is-muted'
                    : 'ch-emb__join'
              }
            >
              {here
                ? t('chEmbRoomHere')
                : closed
                  ? t('chEmbRoomClosed')
                  : full
                    ? t('chEmbRoomFull')
                    : t('chEmbRoomJoin')}
            </button>
          </div>
        )}
      </div>
    </EmbedShell>
  );
});
