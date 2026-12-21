import { memo } from 'react';
import { rpc, useSlice } from '../../core';
import type { ChatLink, ChatMention, ComposeMode, Embed } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { Avatar, CloseIcon, PencilIcon, ReplyIcon } from '../../ui';
import { EmbedCard } from '../embeds/EmbedCard';

export const ComposerContext = memo(function ComposerContext({
  convId,
  mode,
  targetId,
  onCancel,
}: {
  convId: string;
  mode: ComposeMode;
  targetId: string | null;
  onCancel: () => void;
}) {
  const t = useT();
  const msg = useSlice(targetId ? `chat_msg:${convId}:${targetId}` : 'chat_msg:', (m) =>
    targetId ? m : undefined,
  );
  const authorId = msg && !msg.webhook ? msg.author : null;
  const author = useSlice(authorId ? `chat_user:${authorId}` : 'chat_user:', (u) =>
    authorId ? u : undefined,
  );
  if (mode === 'new') return null;

  const snippet =
    msg?.parts
      .map((p) => p.text)
      .join('')
      .trim() ||
    msg?.embeds[0]?.title ||
    (msg?.media.length ? t('chPrevImage') : '');

  return (
    <div data-ui="chat-composer-context" data-mode={mode} className="ch-comp__ctx">
      <span className="ch-comp__ctx-ico">
        {mode === 'edit' ? <PencilIcon size={13} /> : <ReplyIcon size={13} />}
      </span>
      <div className="ch-comp__ctx-copy">
        <span className="ch-comp__ctx-title">
          {mode === 'edit' ? (
            t('chThCompEditing')
          ) : authorId && author?.name ? (
            <StyledNick userId={authorId} name={author.name} compact />
          ) : (
            msg?.webhook?.name || author?.name || t('chThReplyMissing')
          )}
        </span>
        {snippet && <span className="ch-comp__ctx-sub">{snippet}</span>}
      </div>
      <button
        type="button"
        title={t('chThCompCancel')}
        aria-label={t('chThCompCancel')}
        onClick={onCancel}
        className="ch-icon-round"
      >
        <CloseIcon size={13} />
      </button>
    </div>
  );
});

export const ComposerEmbeds = memo(function ComposerEmbeds({
  convId,
  attached,
  links,
}: {
  convId: string;
  attached: readonly Embed[];
  links: readonly ChatLink[];
}) {
  const items = [
    ...attached.map((e) => ({
      key: `a:${e.urn}`,
      embed: e,
      url: null as string | null,
      loading: false,
    })),
    ...links
      .filter((l) => l.loading || (l.embed && !attached.some((a) => a.urn === l.embed?.urn)))
      .map((l) => ({ key: `l:${l.url}`, embed: l.embed, url: l.url, loading: l.loading })),
  ];
  if (items.length === 0) return null;

  return (
    <div data-ui="chat-composer-embeds" className="ch-comp__embeds">
      {items.map((item) =>
        item.embed ? (
          <EmbedCard
            key={item.key}
            embed={item.embed}
            compact
            onRemove={() => {
              if (item.url) {
                void rpc('chat.compose_dismiss_link', { conv: convId, url: item.url }).catch(
                  () => {},
                );
              } else if (item.embed) {
                void rpc('chat.compose_remove_embed', {
                  conv: convId,
                  urn: item.embed.urn,
                }).catch(() => {});
              }
            }}
          />
        ) : (
          <div key={item.key} className="ch-emb-skel">
            <span className="ch-emb-skel__art" />
            <span className="ch-emb-skel__lines">
              <span />
              <span />
            </span>
          </div>
        ),
      )}
    </div>
  );
});

export const MentionPopup = memo(function MentionPopup({
  mention,
  activeIdx,
  onPick,
}: {
  mention: ChatMention;
  activeIdx: number;
  onPick: (userId: string) => void;
}) {
  if (mention.candidates.length === 0) return null;
  return (
    <div data-ui="chat-mention-popup" role="listbox" className="ch-mention-pop">
      {mention.candidates.map((user, idx) => (
        <button
          key={user.id}
          type="button"
          role="option"
          aria-selected={idx === activeIdx}
          onMouseDown={(e) => {
            e.preventDefault();
            onPick(user.id);
          }}
          className={idx === activeIdx ? 'ch-mention-pop__row is-active' : 'ch-mention-pop__row'}
        >
          <Avatar src={user.avatar_url} alt={user.name} size={24} />
          <span className="ch-mention-pop__name">
            <StyledNick userId={user.id} name={user.name} compact />
          </span>
        </button>
      ))}
    </div>
  );
});
