import { memo, useCallback } from 'react';
import { rpc, useSlice } from '../../core';
import type { Embed } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { Avatar, PlayIcon, SendIcon } from '../../ui';
import { openUserProfile } from '../format';
import { EmbedShell } from './EmbedShell';

export const UserEmbed = memo(function UserEmbed({
  embed,
  compact = false,
  onRemove,
}: {
  embed: Embed;
  compact?: boolean;
  onRemove?: () => void;
}) {
  const t = useT();
  const following = useSlice(`reaction:${embed.urn}`, (r) => Boolean(r?.followed));

  const openProfile = useCallback(() => {
    openUserProfile(embed.urn);
  }, [embed.urn]);

  const toggleFollow = useCallback(() => {
    void rpc('ui.chat_embed_toggle_follow', { urn: embed.urn }).catch(() => {});
  }, [embed.urn]);

  const playTop = useCallback(() => {
    void rpc('ui.chat_embed_play_user_top', { urn: embed.urn }).catch(() => {});
  }, [embed.urn]);

  const share = useCallback(() => {
    void rpc('ui.chat_share_open_embed', { embed }).catch(() => {});
  }, [embed]);

  return (
    <EmbedShell kind="user" compact={compact} onRemove={onRemove}>
      <div className="ch-emb__row">
        <button type="button" onClick={openProfile} className="ch-emb__avatar-btn">
          <Avatar src={embed.artworkUrl} alt={embed.title} size={compact ? 44 : 52} />
        </button>
        <div className="ch-emb__body">
          <button type="button" onClick={openProfile} className="ch-emb__title">
            {embed.title}
          </button>
          {embed.artist && <div className="ch-emb__sub">{embed.artist}</div>}
          {!compact && (
            <div className="ch-emb__pills">
              <button
                type="button"
                onClick={toggleFollow}
                className={
                  following ? 'ch-emb__pill is-active' : 'ch-emb__pill ch-emb__pill--accent'
                }
              >
                {following ? t('chEmbUserFollowing') : t('chEmbUserFollow')}
              </button>
              <button type="button" onClick={playTop} className="ch-emb__pill">
                <PlayIcon size={11} />
                <span>{t('chEmbUserTop')}</span>
              </button>
              <button
                type="button"
                title={t('chShareAction')}
                onClick={share}
                className="ch-emb__pill"
              >
                <SendIcon size={12} />
              </button>
            </div>
          )}
        </div>
      </div>
    </EmbedShell>
  );
});
