import { memo, useState } from 'react';
import { rpc } from '../../core';
import type { ChatSegment } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { StyledNick } from '../../nick/StyledNick';
import { navigate } from '../../router';
import { LinkIcon, UsersIcon } from '../../ui';
import { openUserProfile } from '../format';

const SpoilerSpan = memo(function SpoilerSpan({ text }: { text: string }) {
  const t = useT();
  const [shown, setShown] = useState(false);
  return (
    <span
      role="button"
      tabIndex={0}
      aria-label={shown ? undefined : t('chThBubSpoiler')}
      onClick={(e) => {
        e.stopPropagation();
        setShown(true);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          setShown(true);
        }
      }}
      className={shown ? 'ch-seg-spoiler is-open' : 'ch-seg-spoiler'}
    >
      {text}
    </span>
  );
});

const InviteChip = memo(function InviteChip({ token }: { token: string }) {
  const t = useT();
  const [busy, setBusy] = useState(false);

  const join = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const convId = await rpc('ui.chat_invite_join_link', { token });
      if (convId) {
        navigate(`/chats/${encodeURIComponent(convId)}`);
      }
    } finally {
      setBusy(false);
    }
  };

  return (
    <span className="ch-invite-chip">
      <UsersIcon size={13} />
      <button
        type="button"
        disabled={busy}
        onClick={(e) => {
          e.stopPropagation();
          void join();
        }}
        className="ch-invite-chip__btn"
      >
        {t('chThInviteJoin')}
      </button>
    </span>
  );
});

export const MessageText = memo(function MessageText({ parts }: { parts: readonly ChatSegment[] }) {
  if (parts.length === 0) return null;

  return (
    <div className="ch-bub__text">
      {parts.map((seg, i) => {
        if (seg.invite_token) {
          return <InviteChip key={i} token={seg.invite_token} />;
        }
        if (seg.mention) {
          return (
            <button
              key={i}
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                openUserProfile(seg.mention!);
              }}
              className="ch-seg-mention"
            >
              <StyledNick userId={seg.mention} name={seg.text} compact />
            </button>
          );
        }
        if (seg.link) {
          const href = seg.link;
          return (
            <button
              key={i}
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                void rpc('ui.chat_link_open', { url: href }).catch(() => {});
              }}
              className={seg.sc_link ? 'ch-seg-link is-sc' : 'ch-seg-link'}
            >
              {seg.sc_link && <LinkIcon size={11} />}
              <span>{seg.text}</span>
            </button>
          );
        }
        if (seg.spoiler) {
          return <SpoilerSpan key={i} text={seg.text} />;
        }
        if (seg.code) {
          return (
            <code key={i} className="ch-seg-code">
              {seg.text}
            </code>
          );
        }
        if (seg.bold && seg.italic) {
          return (
            <strong key={i}>
              <em>{seg.text}</em>
            </strong>
          );
        }
        if (seg.bold) {
          return <strong key={i}>{seg.text}</strong>;
        }
        if (seg.italic) {
          return <em key={i}>{seg.text}</em>;
        }
        return <span key={i}>{seg.text}</span>;
      })}
    </div>
  );
});
