import { memo, useCallback } from 'react';
import { useSlice } from '../core';
import type { AuthSession } from '../core/gen/rpc';
import { OpenExternalIcon } from '../ui';
import { StudioMarkIcon } from './StudioArtwork';
import { openArtistStudio } from './useArtistStudio';
import './SidebarStudioItem.css';

export type SidebarStudioItemProps = {
  collapsed: boolean;
  visible?: boolean;
  label: string;
  onClick?: () => void;
};

type ExtendedUser = NonNullable<AuthSession['user']> & {
  is_artist?: boolean;
};

function selectIsArtist(session: AuthSession | undefined): boolean {
  const user = session?.user as ExtendedUser | null | undefined;
  return user?.is_artist === true;
}

export const SidebarStudioItem = memo(function SidebarStudioItem({
  collapsed,
  visible,
  label,
  onClick,
}: SidebarStudioItemProps) {
  const isArtist = useSlice('auth.session', selectIsArtist);
  const handleClick = useCallback(() => {
    if (onClick) onClick();
    else openArtistStudio();
  }, [onClick]);

  if (!(visible ?? isArtist)) return null;

  return (
    <button
      type="button"
      data-ui="nav-item"
      data-nav="studio"
      title={collapsed ? label : undefined}
      aria-label={label}
      className="sh-row nav-row sh-row--studio"
      onClick={handleClick}
    >
      <span className="sh-row__icon">
        <StudioMarkIcon size={17} />
      </span>
      <span className={collapsed ? 'sh-row__label is-collapsed' : 'sh-row__label sh-studio__label'}>
        <span className="sh-studio__text">{label}</span>
        <span className="sh-studio__ext" aria-hidden="true">
          <OpenExternalIcon size={12} />
        </span>
      </span>
    </button>
  );
});
