import { memo, useCallback, useState } from 'react';
import { rpc, useIsDownloaded, useSlice } from '../core';
import { useT } from '../i18n';
import { ArrowDownToLineIcon, CheckIcon, IconButton } from '../ui';
import '../ui/SaveCollectionProgress.css';

export const DownloadBtn = memo(function DownloadBtn() {
  const t = useT();
  const urn = useSlice('ui.player_track', (v) => v?.urn ?? null);
  const isLocal = useSlice('ui.player_track', (v) => v?.is_local ?? false);
  const saved = useIsDownloaded(urn);
  const [pending, setPending] = useState(false);

  const onClick = useCallback(() => {
    if (!urn || isLocal || pending) return;
    setPending(true);
    void rpc('ui.offline_toggle_track', { urn })
      .catch(() => {})
      .finally(() => setPending(false));
  }, [urn, isLocal, pending]);

  const label = saved ? t('removeDownload') : t('downloadTrack');

  return (
    <IconButton
      variant="ghost"
      size="md"
      round
      disabled={!urn || isLocal || pending}
      active={saved}
      aria-pressed={saved}
      aria-label={label}
      title={label}
      data-ui="player-download"
      className="npb-btn"
      icon={
        pending ? (
          <span className="ui-save-spin" aria-hidden="true" />
        ) : saved ? (
          <CheckIcon size={16} />
        ) : (
          <ArrowDownToLineIcon size={16} />
        )
      }
      onClick={onClick}
    />
  );
});
