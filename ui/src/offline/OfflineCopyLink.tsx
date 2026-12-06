import { memo } from 'react';
import { useSlice } from '../core';
import { useT } from '../i18n';
import { navigate } from '../router';
import { Button, DownloadIcon } from '../ui';

export const OfflineCopyLink = memo(function OfflineCopyLink({ scope }: { scope: string }) {
  const t = useT();
  const available = useSlice('cache.offline', (o) =>
    Boolean(o?.collections.some((c) => c.scope === scope)),
  );
  if (!available) return null;

  return (
    <Button
      variant="primary"
      pill
      icon={<DownloadIcon size={14} />}
      onClick={() => navigate(`/offline/collection/${encodeURIComponent(scope)}`)}
    >
      {t('openOfflineCopy')}
    </Button>
  );
});
