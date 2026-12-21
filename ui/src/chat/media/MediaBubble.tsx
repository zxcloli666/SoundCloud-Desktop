import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatMsg } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { BubbleMeta } from '../bubbles/BubbleParts';
import { MediaFace } from './MediaFace';
import { AlbumFrame, PendingStatus, PendingTile } from './PendingAlbum';

export function useHasBubbleMedia(msg: ChatMsg): boolean {
  const pending = useSlice('ui.chat_upload_index', (idx) =>
    msg.seq === null ? Boolean(idx?.pending_by_album[msg.client_id]) : false,
  );
  return msg.kind === 'text' && (msg.media.length > 0 || pending);
}

export const MediaBubble = memo(function MediaBubble({
  convId,
  msg,
  solo,
}: {
  convId: string;
  msg: ChatMsg;
  solo: boolean;
}) {
  const t = useT();
  const pending = useSlice('ui.chat_upload_index', (idx) =>
    msg.seq === null ? (idx?.pending_by_album[msg.client_id] ?? null) : null,
  );

  const overlay = solo ? (
    <span className="ch-album__meta-pill">
      <BubbleMeta
        at={msg.at}
        editedAt={msg.edited_at}
        expiresAt={msg.expires_at}
        pinned={msg.pinned}
        tick={msg.tick}
      />
    </span>
  ) : undefined;

  if (msg.kind !== 'text') return null;

  if (pending && pending.ids.length > 0) {
    const showStatus = pending.failed > 0 || pending.done < pending.total;
    return (
      <div className={solo && !showStatus ? 'ch-media-bub is-solo' : 'ch-media-bub'}>
        <AlbumFrame box={pending.album} overlay={showStatus ? undefined : overlay}>
          {(index, style) => {
            const id = pending.ids[index];
            return id ? <PendingTile key={id} id={id} style={style} /> : null;
          }}
        </AlbumFrame>
        {showStatus && <PendingStatus convId={convId} clientId={msg.client_id} pending={pending} />}
        {showStatus && solo && (
          <div className="ch-media-bub__foot">
            <BubbleMeta
              at={msg.at}
              editedAt={msg.edited_at}
              expiresAt={msg.expires_at}
              pinned={msg.pinned}
              tick={msg.tick}
            />
          </div>
        )}
      </div>
    );
  }

  if (msg.media.length === 0 || !msg.album) return null;

  const isLocal = msg.seq === null;
  const openAt = (index: number) => {
    if (isLocal) return;
    void rpc('ui.chat_viewer_open_bubble', {
      conv: convId,
      client_id: msg.client_id,
      index,
    }).catch(() => {});
  };

  return (
    <div className={solo ? 'ch-media-bub is-solo' : 'ch-media-bub'}>
      <AlbumFrame box={msg.album} overlay={overlay}>
        {(index, style) => {
          const mediaId = msg.media[index];
          if (!mediaId) return null;
          return (
            <button
              key={mediaId}
              type="button"
              data-ui="chat-album-tile"
              aria-label={t('chGalTileOpen', { n: index + 1, total: msg.media.length })}
              disabled={isLocal}
              onClick={() => openAt(index)}
              className="ch-album__tile"
              style={style}
            >
              <MediaFace mediaId={mediaId} variant={msg.media.length === 1 ? 'image' : 'thumb'} />
            </button>
          );
        }}
      </AlbumFrame>
    </div>
  );
});
