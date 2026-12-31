import { memo, useCallback, useEffect } from 'react';
import { rpc, useSlice } from '../../core';
import type { Embed } from '../../core/gen/rpc';
import { useLang, useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { Avatar, formatCount, PlayIcon, SendIcon } from '../../ui';
import { openUserProfile } from '../format';
import { tPlural } from '../threadFormat';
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
  const lang = useLang();
  const urn = embed.urn;
  const isNative = urn.startsWith('scd:users:');
  const chatUserId = urn.startsWith('soundcloud:users:')
    ? urn.slice('soundcloud:users:'.length)
    : isNative
      ? urn.slice('scd:users:'.length)
      : '';
  const profile = useSlice(urn ? `user:${urn}` : 'user:', (u) => (urn ? u : undefined));
  const chatUser = useSlice(chatUserId ? `chat_user:${chatUserId}` : 'chat_user:', (u) =>
    chatUserId ? u : undefined,
  );
  const following = useSlice(urn ? `reaction:${urn}` : 'reaction:', (r) =>
    Boolean(urn && r?.followed),
  );

  useEffect(() => {
    if (compact || !urn || isNative) return;
    const key = { list: 'user' as const, urn };
    void rpc('library.open', { key }).catch(() => {});
    void rpc('library.check', { urn }).catch(() => {});
    return () => {
      void rpc('library.close', { key }).catch(() => {});
    };
  }, [compact, isNative, urn]);

  const openProfile = useCallback(() => {
    openUserProfile(urn);
  }, [urn]);

  const toggleFollow = useCallback(() => {
    void rpc('ui.chat_embed_toggle_follow', { urn }).catch(() => {});
  }, [urn]);

  const playTop = useCallback(() => {
    void rpc('ui.chat_embed_play_user_top', { urn }).catch(() => {});
  }, [urn]);

  const share = useCallback(() => {
    void rpc('ui.chat_share_open_embed', { embed }).catch(() => {});
  }, [embed]);

  const avatar = profile?.avatar_url || embed.artwork_url || chatUser?.avatar || null;
  const title = profile?.username || embed.title || chatUser?.name || '';
  const followers = profile?.followers_count;
  const subtitle =
    followers != null
      ? tPlural(
          t,
          lang,
          followers,
          'chEmbUserFollowersOne',
          'chEmbUserFollowersFew',
          'chEmbUserFollowersOther',
          { value: formatCount(followers) },
        )
      : embed.artist;

  return (
    <EmbedShell kind="user" compact={compact} onRemove={onRemove}>
      <div className="ch-emb__row">
        <button type="button" onClick={openProfile} className="ch-emb__avatar-btn">
          <Avatar src={avatar} alt={title} size={compact ? 44 : 48} />
        </button>
        <div className="ch-emb__body">
          <button type="button" onClick={openProfile} className="ch-emb__title">
            <StyledNick userId={urn} name={title} compact />
          </button>
          {subtitle && <div className="ch-emb__sub">{subtitle}</div>}
        </div>
      </div>
      {!compact && (
        <div className="ch-emb__pills">
          {!isNative && (
            <>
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
            </>
          )}
          <button type="button" title={t('chShareAction')} onClick={share} className="ch-emb__pill">
            <SendIcon size={12} />
          </button>
        </div>
      )}
    </EmbedShell>
  );
});
