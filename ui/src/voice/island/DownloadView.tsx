import { memo } from 'react';
import type { VoiceDownloadSummary } from '../../core/gen/rpc';
import { useT } from '../../i18n';
import { HardDriveIcon } from '../../ui';
import { useFormatBytes } from '../format';
import { IconTile } from './parts';

export const DownloadView = memo(function DownloadView({
  summary,
  onOpenSettings,
}: {
  summary: VoiceDownloadSummary;
  onOpenSettings: () => void;
}) {
  const t = useT();
  const bytes = useFormatBytes();

  return (
    <button
      type="button"
      aria-label={t('vxHudOpenModels')}
      onClick={onOpenSettings}
      className="vx-dl"
    >
      <IconTile tone="accent">
        <HardDriveIcon size={15} />
      </IconTile>
      <div className="vx-dl__col">
        <div className="vx-dl__top">
          <span>{t('vxHudDownloading')}</span>
          <span>{summary.percent}%</span>
        </div>
        <div className="vx-dl__bar">
          <div
            className="vx-dl__fill"
            style={{ transform: `scaleX(${Math.max(0, Math.min(1, summary.percent / 100))})` }}
          />
        </div>
        <div className="vx-dl__bytes">
          {bytes(summary.done)} / {bytes(summary.total)}
        </div>
      </div>
    </button>
  );
});
