import { memo } from 'react';
import { useT } from '../i18n';
import { EllipsisIcon } from '../ui';
import { openTrackMenu, type TrackMenuOpenOptions } from './openMenu';
import './RowMenuButton.css';

export const RowMenuButton = memo(function RowMenuButton({
  className,
  ...options
}: TrackMenuOpenOptions & { className?: string }) {
  const t = useT();
  return (
    <button
      type="button"
      data-ui="row-menu"
      aria-label={t('sidebarMore')}
      title={t('sidebarMore')}
      className={className ? `row-more ${className}` : 'row-more'}
      onClick={(event) => openTrackMenu(event, options)}
    >
      <EllipsisIcon size={16} />
    </button>
  );
});
