import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';
import { unreadLabel } from './format';

export const ChatNavBadge = memo(function ChatNavBadge({ collapsed }: { collapsed: boolean }) {
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const count = useSlice('ui.chat_badge', (b) => b?.count ?? 0);
  const mention = useSlice('ui.chat_badge', (b) => b?.mention ?? false);
  if (count <= 0 && !mention) return null;

  const label = mention ? '@' : unreadLabel(count);
  const glow = perf === 'beauty' ? '0 0 12px var(--color-accent-glow)' : undefined;

  return (
    <ProfileScope id="chat-badge">
      {collapsed ? (
        <span
          data-ui="chat-badge"
          data-count={count}
          className="sh-badge-dot"
          aria-hidden="true"
          style={{ boxShadow: glow }}
        />
      ) : (
        <span
          data-ui="chat-badge"
          data-count={count}
          className="sh-badge-num"
          style={{ boxShadow: glow }}
        >
          {label}
        </span>
      )}
    </ProfileScope>
  );
});
