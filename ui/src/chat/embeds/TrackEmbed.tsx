import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import type { Embed } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { ListEndIcon, ListStartIcon, PauseIcon, PlayIcon, SendIcon } from '../../ui';
import { formatMsClock } from '../threadFormat';
import { HeadphonesSmallIcon } from '../threadIcons';
import { EmbedShell, EmbedSleeve, TimestampChip } from './EmbedShell';
import { EmbedWave } from './EmbedWave';

export const TrackEmbed = memo(function TrackEmbed({
  embed,
  compact = false,
  onRemove,
}: {
  embed: Embed;
  compact?: boolean;
  onRemove?: () => void;
}) {
  const t = useT();
  const isCurrent = useSlice('player.now', (n) => n?.track === embed.urn);
  const isPlaying = useSlice('player.now', (n) => n?.track === embed.urn && Boolean(n?.playing));
  const blocked = embed.access === 'blocked';
  const durationMs = embed.durationMs ?? 0;

  const togglePlay = useCallback(() => {
    if (blocked) return;
    void rpc('ui.chat_embed_play_track', { embed, atMs: null }).catch(() => {});
  }, [embed, blocked]);

  const seekTo = useCallback(
    (ms: number) => {
      if (blocked) return;
      void rpc('ui.chat_embed_play_track', { embed, atMs: ms }).catch(() => {});
    },
    [embed, blocked],
  );

  const openTrack = useCallback(() => {
    navigate(`/track/${encodeURIComponent(embed.urn)}`);
  }, [embed.urn]);

  const queueNext = useCallback(() => {
    void rpc('ui.chat_embed_queue_track', { embed, next: true }).catch(() => {});
  }, [embed]);

  const queueEnd = useCallback(() => {
    void rpc('ui.chat_embed_queue_track', { embed, next: false }).catch(() => {});
  }, [embed]);

  const together = useCallback(() => {
    void rpc('ui.chat_embed_listen_together', { embed, atMs: null }).catch(() => {});
  }, [embed]);

  const share = useCallback(() => {
    void rpc('ui.chat_share_open_embed', { embed }).catch(() => {});
  }, [embed]);

  return (
    <EmbedShell kind="track" compact={compact} playing={isPlaying} onRemove={onRemove}>
      <div className="ch-emb__row">
        <EmbedSleeve
          artworkUrl={embed.artworkUrl}
          size={compact ? 48 : 64}
          playing={isPlaying}
          action={
            !blocked ? (
              <button
                type="button"
                aria-label={isPlaying ? t('chEmbTrackPause') : t('chEmbTrackPlay')}
                onClick={togglePlay}
                className={isPlaying ? 'ch-emb__play is-playing' : 'ch-emb__play'}
              >
                {isPlaying ? <PauseIcon size={16} /> : <PlayIcon size={16} />}
              </button>
            ) : null
          }
        />
        <div className="ch-emb__body">
          <div className="ch-emb__top">
            <button type="button" onClick={openTrack} className="ch-emb__title">
              {embed.title}
            </button>
            {embed.atMs ? (
              <TimestampChip atMs={embed.atMs} onClick={() => seekTo(embed.atMs!)} />
            ) : null}
          </div>
          {embed.artist && <div className="ch-emb__sub">{embed.artist}</div>}
          {blocked ? (
            <div className="ch-emb__blocked">{t('chEmbTrackUnavailable')}</div>
          ) : !compact ? (
            <div className="ch-emb__wave-row">
              <EmbedWave
                urn={embed.urn}
                durationMs={durationMs}
                active={isCurrent}
                playing={isPlaying}
                onSeekMs={seekTo}
              />
              {durationMs > 0 && <span className="ch-emb__dur">{formatMsClock(durationMs)}</span>}
            </div>
          ) : null}
        </div>
      </div>
      {!compact && !blocked && (
        <div className="ch-emb__acts">
          <button
            type="button"
            title={t('chEmbTrackPlayNext')}
            onClick={queueNext}
            className="ch-emb__act"
          >
            <ListStartIcon size={13} />
          </button>
          <button
            type="button"
            title={t('chEmbTrackQueue')}
            onClick={queueEnd}
            className="ch-emb__act"
          >
            <ListEndIcon size={13} />
          </button>
          <button
            type="button"
            title={t('chEmbTrackTogether')}
            onClick={together}
            className="ch-emb__act"
          >
            <HeadphonesSmallIcon size={13} />
          </button>
          <button type="button" title={t('chShareAction')} onClick={share} className="ch-emb__act">
            <SendIcon size={13} />
          </button>
        </div>
      )}
    </EmbedShell>
  );
});
