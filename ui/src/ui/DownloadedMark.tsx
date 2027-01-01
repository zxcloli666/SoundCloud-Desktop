import { memo } from 'react';
import { useIsDownloaded } from '../core';
import { useT } from '../i18n';
import { CheckIcon } from './AppIcons';
import './DownloadedMark.css';

export const DownloadedMark = memo(function DownloadedMark({
  urn,
  className,
}: {
  urn?: string | null;
  className?: string;
}) {
  const t = useT();
  const downloaded = useIsDownloaded(urn);
  if (!downloaded) return null;
  const label = t('offDownloadedTitle');
  return (
    <span
      data-ui="downloaded-mark"
      role="img"
      aria-label={label}
      title={label}
      className={className ? `ui-dl-mark ${className}` : 'ui-dl-mark'}
    >
      <CheckIcon size={10} />
    </span>
  );
});
