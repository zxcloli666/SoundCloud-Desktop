import { memo, useCallback, useState } from 'react';
import { rpc, useSlice } from '../../core';
import type { Embed } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { navigate } from '../../router';
import { imageProxyUrl, MusicNoteIcon, PlayIcon, SendIcon } from '../../ui';
import { formatMsClock } from '../threadFormat';
import { BookmarkIcon, ShuffleSmallIcon } from '../threadIcons';
import { EmbedShell } from './EmbedShell';

const MosaicTile = memo(function MosaicTile({ src }: { src: string }) {
  const [brokenSrc, setBrokenSrc] = useState<string | null>(null);

  if (brokenSrc === src) {
    return <div className="ch-emb__mosaic-fallback" />;
  }
  return <img src={src} alt="" decoding="async" onError={() => setBrokenSrc(src)} />;
});

const PlaylistCover = memo(function PlaylistCover({ embed }: { embed: Embed }) {
  const single = imageProxyUrl(embed.artwork_url, 't200x200');
  const [brokenSingle, setBrokenSingle] = useState<string | null>(null);

  if (single && brokenSingle !== single) {
    return (
      <div className="ch-emb__art ch-emb__art--sq">
        <img src={single} alt="" decoding="async" onError={() => setBrokenSingle(single)} />
      </div>
    );
  }
  const thumbs = embed.tracks
    .map((t) => imageProxyUrl(t.artwork_url, 't120x120'))
    .filter((u): u is string => Boolean(u))
    .slice(0, 4);
  if (thumbs.length >= 2) {
    return (
      <div className="ch-emb__mosaic">
        {thumbs.map((src, i) => (
          <MosaicTile key={i} src={src} />
        ))}
      </div>
    );
  }
  return (
    <div className="ch-emb__art ch-emb__art--sq">
      <MusicNoteIcon size={20} />
    </div>
  );
});

export const PlaylistEmbed = memo(function PlaylistEmbed({
  embed,
  compact = false,
  onRemove,
}: {
  embed: Embed;
  compact?: boolean;
  onRemove?: () => void;
}) {
  const t = useT();
  const currentUrn = useSlice('player.now', (n) => n?.track ?? null);
  const saved = useSlice(`reaction:${embed.urn}`, (r) => Boolean(r?.liked));

  const play = useCallback(
    (trackUrn: string | null = null, shuffle = false) => {
      void rpc('ui.chat_embed_play_playlist', { embed, track_urn: trackUrn, shuffle }).catch(
        () => {},
      );
    },
    [embed],
  );

  const toggleSave = useCallback(() => {
    void rpc('ui.chat_embed_toggle_playlist_save', { urn: embed.urn }).catch(() => {});
  }, [embed.urn]);

  const share = useCallback(() => {
    void rpc('ui.chat_share_open_embed', { embed }).catch(() => {});
  }, [embed]);

  const openPlaylist = useCallback(() => {
    navigate(`/playlist/${encodeURIComponent(embed.urn)}`);
  }, [embed.urn]);

  return (
    <EmbedShell kind="playlist" compact={compact} onRemove={onRemove}>
      <div className="ch-emb__row">
        <PlaylistCover embed={embed} />
        <div className="ch-emb__body">
          <button type="button" onClick={openPlaylist} className="ch-emb__title">
            {embed.title}
          </button>
          {embed.artist && <div className="ch-emb__sub">{embed.artist}</div>}
        </div>
      </div>
      {!compact && (
        <div className="ch-emb__pills">
          <button
            type="button"
            onClick={() => play(null, false)}
            className="ch-emb__pill ch-emb__pill--accent"
          >
            <PlayIcon size={11} />
            <span>{t('chEmbPlaylistPlayAll')}</span>
          </button>
          <button
            type="button"
            title={t('chEmbPlaylistShuffle')}
            onClick={() => play(null, true)}
            className="ch-emb__pill"
          >
            <ShuffleSmallIcon size={12} />
          </button>
          <button
            type="button"
            title={saved ? t('chEmbPlaylistSaved') : t('chEmbPlaylistSave')}
            onClick={toggleSave}
            className={saved ? 'ch-emb__pill is-active' : 'ch-emb__pill'}
          >
            <BookmarkIcon size={12} filled={saved} />
          </button>
          <button type="button" title={t('chShareAction')} onClick={share} className="ch-emb__pill">
            <SendIcon size={12} />
          </button>
        </div>
      )}
      {!compact && embed.tracks.length > 0 && (
        <div className="ch-emb__tracks">
          {embed.tracks.slice(0, 5).map((tr, idx) => (
            <button
              key={tr.urn}
              type="button"
              onClick={() => play(tr.urn, false)}
              className={
                currentUrn === tr.urn ? 'ch-emb__track-row is-active' : 'ch-emb__track-row'
              }
            >
              <span className="ch-emb__track-idx">{idx + 1}</span>
              <span className="ch-emb__track-name">{tr.title}</span>
              {tr.duration_ms > 0 && (
                <span className="ch-emb__track-dur">{formatMsClock(tr.duration_ms)}</span>
              )}
            </button>
          ))}
        </div>
      )}
    </EmbedShell>
  );
});
