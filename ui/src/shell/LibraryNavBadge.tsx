import { memo } from 'react';
import { useSlice } from '../core';
import { ProfileScope } from '../core/profile';

export const LibraryNavBadge = memo(function LibraryNavBadge({
  collapsed,
}: {
  collapsed: boolean;
}) {
  const perf = useSlice('themes.look', (l) => l?.perf_mode ?? 'beauty');
  const count = useSlice('ui.library_badge', (b) => b?.count ?? 0);
  const label = useSlice('ui.library_badge', (b) => b?.label ?? null);
  if (count <= 0) return null;

  const glow = perf === 'beauty' ? '0 0 12px var(--color-accent-glow)' : undefined;

  return (
    <ProfileScope id="library-badge">
      {collapsed ? (
        <span
          data-ui="library-badge"
          data-count={count}
          className="sh-badge-dot"
          aria-hidden="true"
          style={{ boxShadow: glow }}
        />
      ) : (
        <span
          data-ui="library-badge"
          data-count={count}
          className="sh-badge-num"
          style={{ boxShadow: glow }}
        >
          {label ?? count}
        </span>
      )}
    </ProfileScope>
  );
});
